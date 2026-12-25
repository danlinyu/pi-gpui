//! Choosing a folder on another machine: a dialog with the folders there as
//! a tree and a field with the path. The system's own dialog only knows this
//! computer.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use gpui::{
    AnyElement, Context, Focusable as _, FontWeight, MouseButton, ScrollStrategy, SharedString,
    Subscription, Task, UniformListScrollHandle, Window, actions, deferred, div, px, relative,
    uniform_list,
};

use super::HubView;
use crate::machine;
use crate::remote_path;
use crate::settings::Settings;
use crate::setups;
use crate::text_input::TextInput;
use crate::ui::prelude::*;

actions!(
    folder_picker,
    [FolderUp, FolderDown, CompleteFolder, CloseFolders]
);

/// The path field is a settings field with more keys.
const CONTEXT: &str = "SettingsField RemoteFolder";
const KEYS: Option<&str> = Some("RemoteFolder");
const ROW_HEIGHT: f32 = 26.;

pub(super) fn bind_keys(cx: &mut gpui::App) {
    use gpui::KeyBinding;
    cx.bind_keys([
        KeyBinding::new("up", FolderUp, KEYS),
        KeyBinding::new("down", FolderDown, KEYS),
        KeyBinding::new("tab", CompleteFolder, KEYS),
        KeyBinding::new("escape", CloseFolders, KEYS),
    ]);
}

/// The two places a tree starts at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Root {
    Home,
    Disk,
}

/// A folder in the tree. The home folder is also somewhere under `/`, so the
/// root is part of it.
type Node = (Root, String);

#[derive(Clone, Debug, PartialEq)]
enum Folders {
    Loading,
    Listed(Vec<String>),
    Failed(String),
}

/// What the tree shows, apart from drawing and loading.
#[derive(Default)]
struct FolderTree {
    home: String,
    /// The subfolders of the folders looked into, by full path.
    listed: HashMap<String, Folders>,
    expanded: BTreeSet<Node>,
    selected: Option<Node>,
}

struct Row {
    node: Node,
    name: String,
    depth: usize,
    expanded: bool,
    loading: bool,
    error: Option<String>,
}

fn join(folder: &str, name: &str) -> String {
    format!("{}/{name}", folder.trim_end_matches('/'))
}

fn parent(path: &str) -> Option<&str> {
    let (parent, name) = path.trim_end_matches('/').rsplit_once('/')?;
    (!name.is_empty()).then_some(if parent.is_empty() { "/" } else { parent })
}

impl FolderTree {
    fn new(home: String) -> Self {
        let node = (Root::Home, home.clone());
        Self {
            home,
            expanded: BTreeSet::from([node.clone()]),
            selected: Some(node),
            ..Self::default()
        }
    }

    /// `~/x` as a full path; nothing for what is no path yet.
    fn full(&self, text: &str) -> Option<String> {
        let text = text.trim();
        let path = match text.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => {
                format!("{}{rest}", self.home)
            }
            _ if text.starts_with('/') => text.to_string(),
            _ => return None,
        };
        let trimmed = path.trim_end_matches('/');
        Some(if trimmed.is_empty() { "/" } else { trimmed }.to_string())
    }

    /// A full path the way the field shows it.
    fn short(&self, path: &str) -> String {
        match path.strip_prefix(&self.home) {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("~{rest}"),
            _ => path.to_string(),
        }
    }

    fn root_of(&self, path: &str) -> Root {
        if self.short(path).starts_with('~') {
            Root::Home
        } else {
            Root::Disk
        }
    }

    /// The folders of the tree that are looked into but not listed yet.
    fn wanted(&self) -> Vec<String> {
        let mut wanted: Vec<String> = self
            .expanded
            .iter()
            .map(|(_, path)| path.clone())
            .filter(|path| !self.listed.contains_key(path))
            .collect();
        wanted.dedup();
        wanted
    }

    fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        self.push((Root::Home, self.home.clone()), "~", 0, &mut rows);
        self.push((Root::Disk, "/".to_string()), "/", 0, &mut rows);
        rows
    }

    fn push(&self, node: Node, name: &str, depth: usize, rows: &mut Vec<Row>) {
        let expanded = self.expanded.contains(&node);
        let folders = self.listed.get(&node.1).filter(|_| expanded);
        rows.push(Row {
            name: name.to_string(),
            depth,
            expanded,
            loading: folders == Some(&Folders::Loading),
            error: match folders {
                Some(Folders::Failed(error)) => Some(error.clone()),
                _ => None,
            },
            node: node.clone(),
        });
        let Some(Folders::Listed(names)) = folders else {
            return;
        };
        for name in names {
            let child = (node.0, join(&node.1, name));
            // Projects are rarely in hidden folders; one shows on the way to
            // what was typed.
            let on_the_way = self.expanded.contains(&child) || self.selected == Some(child.clone());
            if !name.starts_with('.') || on_the_way {
                self.push(child, name, depth + 1, rows);
            }
        }
    }

    fn toggle(&mut self, node: &Node) {
        if !self.expanded.remove(node) {
            self.expanded.insert(node.clone());
            // A folder that could not be read gets another chance.
            if matches!(self.listed.get(&node.1), Some(Folders::Failed(_))) {
                self.listed.remove(&node.1);
            }
        }
    }

    /// Opens the tree along a typed path and selects the folder it names, or
    /// the first one that begins like it. Folders that are not listed yet are
    /// looked at when they are.
    fn follow(&mut self, text: &str) {
        let Some(path) = self.full(text) else {
            self.selected = None;
            return;
        };
        let root = self.root_of(&path);
        // `~/code/` is inside code, `~/co` still in the home folder.
        let inside = text.trim().ends_with('/') || path == self.home || path == "/";
        let folder = if inside {
            path.clone()
        } else {
            parent(&path).unwrap_or("/").to_string()
        };
        let top = match root {
            Root::Home => self.home.clone(),
            Root::Disk => "/".to_string(),
        };
        let mut step = Some(folder.as_str());
        while let Some(current) = step {
            self.expanded.insert((root, current.to_string()));
            step = (current != top).then(|| parent(current)).flatten();
        }
        if inside {
            self.selected = Some((root, path));
            return;
        }
        let typed = path.rsplit('/').next().unwrap_or_default().to_lowercase();
        let names = match self.listed.get(&folder) {
            Some(Folders::Listed(names)) => names.as_slice(),
            _ => &[],
        };
        let name = names
            .iter()
            .find(|name| join(&folder, name) == path)
            .or_else(|| {
                names
                    .iter()
                    .find(|name| name.to_lowercase().starts_with(&typed))
            });
        self.selected = name.map(|name| (root, join(&folder, name)));
    }

    /// The selected folder when the field does not name it completely.
    fn completion(&self, text: &str) -> Option<String> {
        let (_, selected) = self.selected.as_ref()?;
        (self.full(text).as_ref() != Some(selected)).then(|| self.short(selected))
    }
}

pub(super) struct FolderPicker {
    setup: SharedString,
    host: String,
    input: gpui::Entity<TextInput>,
    tree: FolderTree,
    /// The text the tree was last matched to; a click changes both.
    followed: String,
    error: Option<String>,
    adding: bool,
    loads: BTreeMap<String, Task<()>>,
    scroll: UniformListScrollHandle,
    _subscription: Subscription,
}

impl FolderPicker {
    pub(super) fn is_loading(&self) -> bool {
        let mut folders = self.tree.listed.values();
        folders.any(|folders| *folders == Folders::Loading)
    }
}

impl HubView {
    pub(super) fn pick_folder(
        &mut self,
        setup: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = setups::named(&Settings::get(cx).remote_setups, &Some(setup.clone()))
            .and_then(|setup| setup.launch.host.clone());
        let Some(host) = host else {
            return;
        };
        let Some(home) = machine::get(&host).home() else {
            // Not reached yet: there is nothing to show.
            self.notice = Some((t!("remote-connecting", host = host), Color::Default));
            cx.notify();
            return;
        };
        let input = cx.new(|cx| {
            let mut input = TextInput::single_line(t!("remote-folder-placeholder"), cx);
            input.set_text("~/".to_string(), cx);
            input
        });
        let subscription = cx.observe(&input, |this, _, cx| this.folder_typed(cx));
        window.focus(&input.read(cx).focus_handle(cx));
        self.folder_picker = Some(FolderPicker {
            setup: setup.clone(),
            host,
            input,
            tree: FolderTree::new(home.display().to_string()),
            followed: "~/".to_string(),
            error: None,
            adding: false,
            loads: BTreeMap::new(),
            scroll: UniformListScrollHandle::new(),
            _subscription: subscription,
        });
        self.load_folders(cx);
        cx.notify();
    }

    fn folder_typed(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.folder_picker else {
            return;
        };
        let text = picker.input.read(cx).text().to_string();
        if text != picker.followed {
            picker.tree.follow(&text);
            picker.followed = text;
            picker.error = None;
            self.load_folders(cx);
            self.show_selected_folder();
        }
        cx.notify();
    }

    /// Lists the open folders that are not listed yet.
    fn load_folders(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.folder_picker else {
            return;
        };
        for folder in picker.tree.wanted() {
            picker.tree.listed.insert(folder.clone(), Folders::Loading);
            let path = remote_path::join(&picker.host, &folder);
            let list = cx.background_spawn(async move {
                let mut names: Vec<String> = crate::place::read_dir(&path)?
                    .into_iter()
                    .filter(|entry| entry.is_dir)
                    .map(|entry| entry.name)
                    .collect();
                names.sort_by_key(|name| name.to_lowercase());
                Ok::<_, std::io::Error>(names)
            });
            let task = cx.spawn({
                let folder = folder.clone();
                async move |this, cx| {
                    let names = list.await;
                    this.update(cx, |this, cx| {
                        let Some(picker) = &mut this.folder_picker else {
                            return;
                        };
                        let folders = match names {
                            Ok(names) => Folders::Listed(names),
                            Err(error) => Folders::Failed(error.to_string()),
                        };
                        picker.tree.listed.insert(folder, folders);
                        // The field may have been waiting for these names.
                        let typed = picker.input.read(cx).text();
                        if picker.tree.completion(&typed).is_some()
                            || picker.tree.selected.is_none()
                        {
                            picker.tree.follow(&typed);
                            this.show_selected_folder();
                        }
                        this.load_folders(cx);
                        cx.notify();
                    })
                    .ok();
                }
            });
            picker.loads.insert(folder, task);
        }
    }

    fn show_selected_folder(&self) {
        let Some(picker) = &self.folder_picker else {
            return;
        };
        let rows = picker.tree.rows();
        let selected = rows
            .iter()
            .position(|row| Some(&row.node) == picker.tree.selected.as_ref());
        if let Some(index) = selected {
            picker.scroll.scroll_to_item(index, ScrollStrategy::Center);
        }
    }

    /// Selects a folder and writes it into the field.
    fn select_folder(&mut self, node: Node, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.folder_picker else {
            return;
        };
        let text = picker.tree.short(&node.1);
        picker.tree.selected = Some(node);
        picker.followed = text.clone();
        picker.error = None;
        picker
            .input
            .update(cx, |input, cx| input.set_text(text, cx));
        cx.notify();
    }

    fn move_folder_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(picker) = &self.folder_picker else {
            return;
        };
        let rows = picker.tree.rows();
        let current = rows
            .iter()
            .position(|row| Some(&row.node) == picker.tree.selected.as_ref())
            .map_or(-1, |index| index as isize);
        let next = (current + delta).clamp(0, rows.len() as isize - 1) as usize;
        let node = rows[next].node.clone();
        self.select_folder(node, cx);
        self.show_selected_folder();
    }

    /// Tab: the selected folder into the field, ready to type on in it.
    fn complete_folder(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = &self.folder_picker else {
            return;
        };
        if let Some((_, selected)) = &picker.tree.selected {
            let text = format!("{}/", picker.tree.short(selected).trim_end_matches('/'));
            let input = picker.input.clone();
            input.update(cx, |input, cx| input.set_text(text, cx));
        }
    }

    pub(super) fn close_folder_picker(&mut self, cx: &mut Context<Self>) {
        self.folder_picker = None;
        cx.notify();
    }

    /// Enter: first completes what was typed, then adds the folder.
    fn confirm_folder(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = &self.folder_picker else {
            return;
        };
        let typed = picker.input.read(cx).text();
        if picker.tree.completion(&typed).is_some() {
            self.complete_folder(cx);
        } else {
            self.add_picked_folder(cx);
        }
    }

    fn add_picked_folder(&mut self, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.folder_picker else {
            return;
        };
        let typed = picker.input.read(cx).text();
        let Some(path) = picker.tree.full(&typed).filter(|_| !picker.adding) else {
            return;
        };
        picker.adding = true;
        picker.error = None;
        let path = remote_path::join(&picker.host, path);
        let name = picker.setup.clone();
        // pi keeps sessions by the real path, so that is what gets saved.
        let check = cx.background_spawn(async move {
            let path = crate::place::canonical(&path)?;
            let metadata = crate::place::metadata(&path)?;
            Ok::<_, std::io::Error>((path, metadata.is_dir))
        });
        cx.spawn(async move |this, cx| {
            let checked = check.await;
            this.update(cx, |this, cx| {
                // Closed or opened anew meanwhile.
                let Some(picker) = this.folder_picker.as_mut().filter(|picker| picker.adding)
                else {
                    return;
                };
                picker.adding = false;
                match checked {
                    Ok((path, true)) => {
                        this.folder_picker = None;
                        this.add_remote_project(&name, path, cx);
                    }
                    Ok((_, false)) => picker.error = Some(t!("remote-not-a-folder")),
                    Err(error) => picker.error = Some(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn render_folder_rows(
        &self,
        range: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(picker) = &self.folder_picker else {
            return Vec::new();
        };
        let colors = cx.theme().colors.clone();
        let step = indent_step(Settings::get(cx));
        let rows = picker.tree.rows();
        rows.into_iter()
            .enumerate()
            .skip(range.start)
            .take(range.len())
            .map(|(index, row)| {
                let selected = picker.tree.selected.as_ref() == Some(&row.node);
                let (icon, chevron) = if row.expanded {
                    (IconName::FolderOpen, IconName::ChevronDown)
                } else {
                    (IconName::Folder, IconName::ChevronRight)
                };
                let marker = if row.loading {
                    Spinner::new().size(IconSize::XSmall).into_any_element()
                } else {
                    Icon::new(chevron)
                        .size(IconSize::XSmall)
                        .color(Color::Muted)
                        .into_any_element()
                };
                let node = row.node.clone();
                h_flex()
                    .id(("folder", index))
                    .h(ui_px(ROW_HEIGHT, cx))
                    .w_full()
                    .pl(px(6.) + step * row.depth as f32)
                    .pr(px(8.))
                    .gap(px(5.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(selected, |this| this.bg(colors.ghost_element_selected))
                    .when(!selected, |this| {
                        this.hover(|style| style.bg(colors.ghost_element_hover))
                    })
                    .child(
                        div()
                            .id(("folder-chevron", index))
                            .on_click(cx.listener({
                                let node = node.clone();
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_folder(&node, cx);
                                }
                            }))
                            .child(marker),
                    )
                    .child(Icon::new(icon).size(IconSize::XSmall).color(Color::Muted))
                    .child(
                        Label::new(row.name.clone())
                            .size(LabelSize::Small)
                            .truncate(),
                    )
                    .children(row.error.map(|error| {
                        Label::new(error)
                            .size(LabelSize::XSmall)
                            .color(Color::Warning)
                            .truncate()
                    }))
                    // Opens a folder on the first click and folds it on the
                    // next one.
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if selected || !row.expanded {
                            this.toggle_folder(&node, cx);
                        }
                        this.select_folder(node.clone(), cx);
                        if let Some(picker) = &this.folder_picker {
                            window.focus(&picker.input.read(cx).focus_handle(cx));
                        }
                    }))
                    .into_any_element()
            })
            .collect()
    }

    fn toggle_folder(&mut self, node: &Node, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.folder_picker {
            picker.tree.toggle(node);
            self.load_folders(cx);
            cx.notify();
        }
    }

    pub(super) fn render_folder_picker(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let picker = self.folder_picker.as_ref()?;
        let colors = cx.theme().colors.clone();
        let count = picker.tree.rows().len();
        let typed = picker.input.read(cx).text();
        let complete = picker.tree.full(&typed).is_some();
        let dialog = v_flex()
            .id("folder-picker")
            .w(px(520.))
            .max_w(relative(0.9))
            .h(ui_px(500., cx))
            .max_h(relative(0.86))
            .p(px(16.))
            .gap(px(12.))
            .rounded(px(12.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .occlude()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &FolderUp, _, cx| this.move_folder_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &FolderDown, _, cx| this.move_folder_selection(1, cx)))
            .on_action(cx.listener(|this, _: &CompleteFolder, _, cx| this.complete_folder(cx)))
            .on_action(cx.listener(|this, _: &CloseFolders, _, cx| this.close_folder_picker(cx)))
            .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| this.confirm_folder(cx)))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        Icon::new(IconName::Server)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(t!("remote-folder-title", name = picker.setup))
                            .weight(FontWeight::MEDIUM)
                            .truncate(),
                    ),
            )
            .child(
                div()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border_focused)
                    .bg(colors.editor_background)
                    .child(picker.input.clone()),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(colors.panel_background)
                    .child(
                        uniform_list(
                            "folder-tree",
                            count,
                            cx.processor(|this, range, _, cx| this.render_folder_rows(range, cx)),
                        )
                        .track_scroll(picker.scroll.clone())
                        .size_full()
                        .p(px(4.)),
                    )
                    .child(Scrollbar::new(
                        "folder-tree-scrollbar",
                        picker.scroll.clone(),
                    )),
            )
            .children(picker.error.clone().map(|error| {
                Label::new(error)
                    .size(LabelSize::Small)
                    .color(Color::Warning)
            }))
            .child(
                h_flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("folder-picker-cancel", t!("hub-cancel"))
                            .on_click(cx.listener(|this, _, _, cx| this.close_folder_picker(cx))),
                    )
                    .child(
                        Button::new("folder-picker-add", t!("remote-add-project"))
                            .style(ButtonStyle::Tinted(TintColor::Accent))
                            .disabled(!complete || picker.adding)
                            .on_click(cx.listener(|this, _, _, cx| this.add_picked_folder(cx))),
                    ),
            );
        let backdrop = div()
            .id("folder-picker-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(0.45))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_folder_picker(cx)),
            )
            // A click in the dialog is not a click beside it.
            .child(dialog.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()));
        Some(deferred(backdrop).with_priority(2).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> FolderTree {
        let mut tree = FolderTree::new("/home/me".to_string());
        let mut list = |path: &str, names: &[&str]| {
            let names = names.iter().map(|name| name.to_string()).collect();
            tree.listed.insert(path.to_string(), Folders::Listed(names));
        };
        list("/home/me", &[".config", "code", "Pictures", "projects"]);
        list("/home/me/projects", &["api", "site"]);
        list("/", &["etc", "home"]);
        tree
    }

    fn shown(tree: &FolderTree) -> Vec<String> {
        let rows = tree.rows();
        rows.iter()
            .map(|row| format!("{}{}", "  ".repeat(row.depth), row.name))
            .collect()
    }

    fn selected(tree: &FolderTree) -> Option<&str> {
        tree.selected.as_ref().map(|(_, path)| path.as_str())
    }

    #[test]
    fn starts_with_the_home_folder_open() {
        assert_eq!(
            shown(&tree()),
            ["~", "  code", "  Pictures", "  projects", "/"]
        );
    }

    #[test]
    fn typing_opens_the_way_and_selects() {
        let mut tree = tree();
        tree.follow("~/pro");
        assert_eq!(selected(&tree), Some("/home/me/projects"));
        assert_eq!(tree.completion("~/pro").as_deref(), Some("~/projects"));
        // The exact name wins over one that only begins like it.
        tree.follow("~/projects");
        assert_eq!(tree.completion("~/projects"), None);
        tree.follow("~/projects/s");
        assert_eq!(selected(&tree), Some("/home/me/projects/site"));
        assert!(shown(&tree).contains(&"    site".to_string()));
        tree.follow("~/projects/");
        assert_eq!(selected(&tree), Some("/home/me/projects"));
        tree.follow("~/projects/nothing");
        assert_eq!(selected(&tree), None);
        tree.follow("relative");
        assert_eq!(selected(&tree), None);
    }

    #[test]
    fn a_path_elsewhere_is_found_from_the_top() {
        let mut tree = tree();
        tree.follow("/srv/www/a");
        assert_eq!(tree.wanted(), ["/srv", "/srv/www"]);
        tree.follow("/home/me/code");
        // The home folder has one place, however it is written.
        assert_eq!(tree.selected, Some((Root::Home, "/home/me/code".into())));
        assert_eq!(tree.short("/home/me/code"), "~/code");
        assert_eq!(tree.short("/home/meow"), "/home/meow");
        assert_eq!(tree.full("~").as_deref(), Some("/home/me"));
        assert_eq!(tree.full("/").as_deref(), Some("/"));
        assert_eq!(tree.full("~other/x"), None);
    }

    #[test]
    fn hidden_folders_show_when_they_are_meant() {
        let mut tree = tree();
        tree.follow("~/.co");
        assert_eq!(selected(&tree), Some("/home/me/.config"));
        assert!(shown(&tree).contains(&"  .config".to_string()));
        tree.follow("~/code");
        assert!(!shown(&tree).contains(&"  .config".to_string()));
    }

    #[test]
    fn a_folder_that_failed_is_tried_again() {
        let mut tree = tree();
        let node = (Root::Disk, "/etc".to_string());
        tree.toggle(&node);
        tree.listed
            .insert("/etc".into(), Folders::Failed("denied".into()));
        tree.toggle(&node);
        assert!(tree.wanted().is_empty());
        tree.toggle(&node);
        assert_eq!(tree.wanted(), ["/etc"]);
    }
}
