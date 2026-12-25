//! pi setups in the interface: the menu of a project that picks its setup,
//! and the list of setups on the Settings page. See `crate::setups`.

use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, App, Context, ElementId, Pixels, Point, SharedString, anchored, deferred, div, px,
};

use super::{HubView, InstallationState, OpenSettings, SETTINGS_FIELD_CONTEXT};
use crate::settings::{self, Settings};
use crate::setups::{self, PiSetup, SetupKey};
use crate::text_input::TextInput;
use crate::ui::prelude::*;

/// The fields of a setup that Settings edits; `env` and `args` are edited in
/// the file.
const FIELDS: [&str; 3] = ["name", "agent_dir", "executable"];

fn field_key(setup: &str, field: &str) -> String {
    format!("{setup}\n{field}")
}

/// The name of a setup in a small frame, as the sidebar and its footer show
/// a setup that is not the default one.
pub(super) fn setup_tag(name: SharedString, cx: &App) -> gpui::Div {
    div()
        .flex_none()
        .h(ui_px(16., cx))
        .px(px(5.))
        .flex()
        .items_center()
        .rounded(px(4.))
        .border_1()
        .border_color(cx.theme().colors.border_variant)
        .child(
            Label::new(name)
                .size(LabelSize::XSmall)
                .color(Color::Muted)
                .truncate(),
        )
}

/// The menu of a project in the sidebar.
pub(super) struct ProjectMenu {
    pub project: PathBuf,
    pub position: Point<Pixels>,
}

impl HubView {
    /// Writes `pi_setups`. The settings observer then checks the pi of what
    /// changed and moves the open sessions over (`setups_changed`).
    fn write_setups(&mut self, setups: &[PiSetup], cx: &mut Context<Self>) {
        settings::set(cx, "pi_setups", setups::to_json(setups));
    }

    /// The name of a setup as the interface shows it.
    pub(super) fn setup_label(key: &SetupKey) -> SharedString {
        key.clone().unwrap_or_else(|| t!("setups-default").into())
    }

    pub(super) fn open_project_menu(
        &mut self,
        project: PathBuf,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        // It offers the setups of this computer.
        if crate::remote_path::is_remote(&project) {
            return;
        }
        self.project_menu = Some(ProjectMenu { project, position });
        cx.notify();
    }

    /// After the name of a project that is not on the default setup: the
    /// name of its setup. A click opens the project menu.
    pub(super) fn render_setup_tag(
        &self,
        project: &Path,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let name = self.setup_key(project, cx)?;
        let hover = cx.theme().colors.element_hover;
        let project = project.to_path_buf();
        Some(
            setup_tag(name, cx)
                .id(ElementId::Name(
                    format!("setup-tag:{}", project.display()).into(),
                ))
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    // The row under the tag would fold the project.
                    cx.stop_propagation();
                    this.open_project_menu(project.clone(), window.mouse_position(), cx);
                }))
                .into_any_element(),
        )
    }

    fn assign_setup(&mut self, project: &Path, key: SetupKey, cx: &mut Context<Self>) {
        let current = Settings::get(cx).pi_setups.clone();
        if setups::of_project(&current, project).map(|setup| setup.name.clone()) == key {
            return;
        }
        self.write_setups(&setups::assign(&current, project, &key), cx);
    }

    /// Right-click on a project: which pi it runs on.
    pub(super) fn render_project_menu(
        &self,
        menu: &ProjectMenu,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let current = self.setup_key(&menu.project, cx);
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(
            Settings::get(cx)
                .pi_setups
                .iter()
                .map(|setup| Some(setup.name.clone())),
        );
        let items = keys.into_iter().enumerate().map(|(index, key)| {
            let selected = key == current;
            let project = menu.project.clone();
            h_flex()
                .id(("project-setup", index))
                .h(ui_px(28., cx))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(
                    // Keeps the names in one column: as wide as the check mark.
                    div().w(ui_px(12., cx)).when(selected, |this| {
                        this.child(Icon::new(IconName::Check).size(IconSize::XSmall))
                    }),
                )
                .child(
                    Label::new(Self::setup_label(&key))
                        .size(LabelSize::Small)
                        .truncate(),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.project_menu = None;
                    this.assign_setup(&project, key.clone(), cx);
                    cx.notify();
                }))
        });
        deferred(
            anchored().position(menu.position).child(
                v_flex()
                    .id("project-menu")
                    .w(px(220.))
                    .p(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.elevated_surface_background)
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.project_menu = None;
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .id("project-new-worktree")
                            .h(ui_px(28., cx))
                            .px(px(8.))
                            .gap(px(8.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(|style| style.bg(colors.element_hover))
                            .child(
                                Icon::new(IconName::Fork)
                                    .size(IconSize::XSmall)
                                    .color(Color::Accent),
                            )
                            .child(Label::new(t!("worktree-new-session")).size(LabelSize::Small))
                            .on_click(cx.listener({
                                let project = menu.project.clone();
                                move |this, _, _, cx| {
                                    this.project_menu = None;
                                    this.create_worktree_session(project.clone(), cx);
                                }
                            })),
                    )
                    .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                    .child(
                        div().px(px(8.)).py(px(4.)).child(
                            Label::new(t!("setups-menu-title"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        ),
                    )
                    .children(items)
                    .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                    .child(
                        h_flex()
                            .id("project-setups-manage")
                            .h(ui_px(28., cx))
                            .px(px(8.))
                            .gap(px(8.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(|style| style.bg(colors.element_hover))
                            .child(Icon::new(IconName::Settings).size(IconSize::XSmall))
                            .child(Label::new(t!("setups-manage")).size(LabelSize::Small))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.project_menu = None;
                                this.open_settings(&OpenSettings, window, cx);
                            })),
                    ),
            ),
        )
        .with_priority(1)
        .into_any_element()
    }

    // The Settings page.

    /// A text field for each editable field of each setup; fields of setups
    /// that are gone are dropped, and the others show what the file says.
    pub(super) fn ensure_setup_fields(&mut self, cx: &mut Context<Self>) {
        let setups = Settings::get(cx).pi_setups.clone();
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let wanted: Vec<String> = setups
            .iter()
            .flat_map(|setup| FIELDS.map(|field| field_key(&setup.name, field)))
            .collect();
        page.setup_fields.retain(|key, _| wanted.contains(key));
        for setup in &setups {
            for field in FIELDS {
                let value = match field {
                    "name" => setup.name.to_string(),
                    "agent_dir" => setup
                        .launch
                        .agent_dir
                        .as_deref()
                        .map(crate::sessions::display_path)
                        .unwrap_or_default(),
                    _ => setup
                        .launch
                        .executable
                        .as_deref()
                        .map(crate::sessions::display_path)
                        .unwrap_or_default(),
                };
                let placeholder = match field {
                    "name" => t!("setups-field-name"),
                    "agent_dir" => "~/.pi/agent".to_string(),
                    _ => t!("setups-field-pi-placeholder"),
                };
                let input = page
                    .setup_fields
                    .entry(field_key(&setup.name, field))
                    .or_insert_with(|| cx.new(|cx| TextInput::single_line(placeholder, cx)))
                    .clone();
                input.update(cx, |input, cx| {
                    if input.text() != value {
                        input.set_text(value, cx);
                    }
                });
            }
        }
    }

    /// Saves a field of a setup when it is confirmed or loses focus. A name
    /// that is empty or taken goes back to what it was.
    fn commit_setup_field(
        &mut self,
        setup: &SharedString,
        field: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self
            .settings_page
            .as_ref()
            .and_then(|page| page.setup_fields.get(&field_key(setup, field)))
            .cloned()
        else {
            return;
        };
        let text = input.read(cx).text().trim().to_string();
        let mut setups = Settings::get(cx).pi_setups.clone();
        let taken = setups
            .iter()
            .any(|other| other.name != *setup && other.name.eq_ignore_ascii_case(&text));
        let Some(edited) = setups.iter_mut().find(|other| other.name == *setup) else {
            return;
        };
        let before = edited.clone();
        let path = (!text.is_empty()).then(|| setups::expand(&text));
        match field {
            "name" if text.is_empty() || taken => {}
            "name" => edited.name = text.into(),
            "agent_dir" => edited.launch.agent_dir = path,
            _ => edited.launch.executable = path,
        }
        if *edited == before {
            // Nothing to save: show the saved value again.
            self.ensure_setup_fields(cx);
            return;
        }
        if self.providers_setup.as_ref() == Some(setup) {
            self.providers_setup = Some(edited.name.clone());
        }
        self.write_setups(&setups, cx);
    }

    fn add_setup(&mut self, cx: &mut Context<Self>) {
        let mut setups = Settings::get(cx).pi_setups.clone();
        // "Setup 2" with its own folder `~/.pi/setup-2`: a separate set of
        // accounts is what a setup is mostly for.
        let number = (1..)
            .find(|number| {
                let name = t!("setups-new-name", number = *number);
                !setups
                    .iter()
                    .any(|setup| setup.name.eq_ignore_ascii_case(&name))
            })
            .unwrap_or(1);
        let mut setup = PiSetup {
            name: t!("setups-new-name", number = number).into(),
            ..PiSetup::default()
        };
        setup.launch.agent_dir = Some(setups::expand(&format!("~/.pi/setup-{number}")));
        setups.push(setup);
        self.write_setups(&setups, cx);
    }

    fn remove_setup(&mut self, name: &SharedString, cx: &mut Context<Self>) {
        let mut setups = Settings::get(cx).pi_setups.clone();
        setups.retain(|setup| setup.name != *name);
        self.write_setups(&setups, cx);
    }

    /// Which setup the Model providers section is about.
    pub(super) fn show_providers_of(&mut self, key: SetupKey, cx: &mut Context<Self>) {
        if self.providers_setup == key {
            return;
        }
        self.providers_setup = key;
        self.providers = None;
        self.ensure_providers(cx);
        cx.notify();
    }

    /// The setups section of the Settings page.
    pub(super) fn render_setups(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let settings = Settings::get(cx);
        let setups = settings.pi_setups.clone();
        let problems = settings.pi_setup_problems.clone();
        let mut rows: Vec<AnyElement> = Vec::new();
        rows.push(
            div()
                .py(px(12.))
                .child(
                    Label::new(t!("setups-about"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element(),
        );

        // The default setup is always there and has nothing to edit.
        let status = |key: &SetupKey, projects: usize| -> (String, Color) {
            let count = t!("setups-projects", count = projects);
            match self.installation_of(key) {
                InstallationState::Checking => (t!("setup-checking-pi"), Color::Muted),
                InstallationState::Ready(installation) => (
                    format!("pi {} · {count}", installation.version),
                    Color::Muted,
                ),
                InstallationState::Failed(error) => (error.to_string(), Color::Warning),
            }
        };
        let default_projects = self.projects_on(&None, cx).len();
        let (text, color) = status(&None, default_projects);
        rows.push(
            h_flex()
                .py(px(10.))
                .gap(px(12.))
                .border_b_1()
                .border_color(colors.border_variant)
                .child(Label::new(t!("setups-default")))
                .child(Label::new(text).size(LabelSize::Small).color(color))
                .into_any_element(),
        );

        let Some(page) = &self.settings_page else {
            return rows;
        };
        for (index, setup) in setups.iter().enumerate() {
            let key = Some(setup.name.clone());
            let (text, color) = status(&key, setup.projects.len());
            // A field `width` wide, or as wide as there is room for.
            let field = |name: &'static str, width: Option<f32>, cx: &mut Context<Self>| {
                let setup_name = setup.name.clone();
                let input = page
                    .setup_fields
                    .get(&field_key(&setup.name, name))
                    .cloned();
                div()
                    .map(|this| match width {
                        Some(width) => this.w(px(width)),
                        None => this.w_full(),
                    })
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.editor_background)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener({
                        let setup_name = setup_name.clone();
                        move |this, _: &crate::chat::Submit, _, cx| {
                            this.commit_setup_field(&setup_name, name, cx)
                        }
                    }))
                    .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                        this.commit_setup_field(&setup_name, name, cx)
                    }))
                    .children(input)
            };
            let labeled = |label: String, control: gpui::Div| {
                v_flex()
                    .gap(px(3.))
                    .child(
                        Label::new(label)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(control)
            };
            let extras =
                (!setup.launch.env.is_empty() || !setup.launch.args.is_empty()).then(|| {
                    t!(
                        "setups-extras",
                        variables = setup.launch.env.len(),
                        arguments = setup.launch.args.len()
                    )
                });
            rows.push(
                v_flex()
                    .py(px(12.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(colors.border_variant)
                    .child(
                        h_flex()
                            .items_end()
                            .gap(px(8.))
                            .child(labeled(
                                t!("setups-field-name"),
                                field("name", Some(140.), cx),
                            ))
                            .child(
                                labeled(t!("setups-field-agent-dir"), field("agent_dir", None, cx))
                                    .flex_1(),
                            )
                            .child(
                                IconButton::new(("remove-setup", index), IconName::Trash)
                                    .icon_size(IconSize::XSmall)
                                    .tooltip(Tooltip::text(t!("setups-remove")))
                                    .on_click(cx.listener({
                                        let name = setup.name.clone();
                                        move |this, _, _, cx| this.remove_setup(&name, cx)
                                    })),
                            ),
                    )
                    .child(labeled(
                        t!("setups-field-pi"),
                        field("executable", None, cx),
                    ))
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .child(Label::new(text).size(LabelSize::Small).color(color))
                            .children(extras.map(|extras| {
                                Label::new(extras)
                                    .size(LabelSize::Small)
                                    .color(Color::Placeholder)
                            })),
                    )
                    .into_any_element(),
            );
        }
        rows.push(
            h_flex()
                .py(px(12.))
                .child(
                    Button::new("new-setup", t!("setups-new"))
                        .icon(IconName::Plus)
                        .on_click(cx.listener(|this, _, _, cx| this.add_setup(cx))),
                )
                .into_any_element(),
        );
        if !problems.is_empty() {
            rows.push(
                v_flex()
                    .mt(px(8.))
                    .gap(px(4.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(6.))
                    .bg(colors.warning_background)
                    .children(problems.into_iter().map(|problem| {
                        h_flex()
                            .gap(px(8.))
                            .child(
                                Icon::new(IconName::Warning)
                                    .size(IconSize::XSmall)
                                    .color(Color::Warning),
                            )
                            .child(Label::new(problem).size(LabelSize::Small))
                    }))
                    .into_any_element(),
            );
        }
        rows
    }

    /// Above the providers: which setup's accounts they are, when there is
    /// more than the default one.
    pub(super) fn render_providers_setup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = cx.theme().colors.clone();
        let setups: Vec<PiSetup> = Settings::get(cx).all_setups().cloned().collect();
        if setups.is_empty() {
            return None;
        }
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(setups.iter().map(|setup| Some(setup.name.clone())));
        Some(
            h_flex()
                .pt(px(12.))
                .gap(px(10.))
                .child(
                    Label::new(t!("setups-providers-of"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .p(px(2.))
                        .gap(px(2.))
                        .rounded(px(7.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.element_background)
                        .children(keys.into_iter().enumerate().map(|(index, key)| {
                            let selected = key == self.providers_setup;
                            div()
                                .id(("providers-setup", index))
                                .h(ui_px(24., cx))
                                .px(px(10.))
                                .flex()
                                .items_center()
                                .rounded(px(5.))
                                .border_1()
                                .cursor_pointer()
                                .when(selected, |this| {
                                    this.bg(colors.elevated_surface_background)
                                        .border_color(colors.border)
                                })
                                .when(!selected, |this| {
                                    this.border_color(gpui::transparent_black())
                                        .hover(|style| style.bg(colors.ghost_element_hover))
                                })
                                .child(
                                    Label::new(Self::setup_label(&key))
                                        .size(LabelSize::Small)
                                        .color(if selected {
                                            Color::Default
                                        } else {
                                            Color::Muted
                                        }),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_providers_of(key.clone(), cx)
                                }))
                        })),
                )
                .into_any_element(),
        )
    }
}
