//! Git worktree session lifecycle and title-bar worktree actions menu.

use std::path::{Path, PathBuf};

use gpui::{AnyElement, Context, MouseButton, Pixels, Point, anchored, deferred, div, point, px};

use super::*;
use crate::worktree::{self, WorktreeInfo};

pub(super) struct WorktreeMenu {
    pub info: WorktreeInfo,
    pub position: Point<Pixels>,
}

impl HubView {
    /// Inspects whether `workspace` is a linked git worktree off the UI thread.
    pub(super) fn inspect_worktree_async(&mut self, workspace: PathBuf, cx: &mut Context<Self>) {
        if self.worktree_cache.contains_key(&workspace) {
            return;
        }
        // Mark as known (None until loaded) so we don't spawn duplicate checks.
        self.worktree_cache.insert(workspace.clone(), None);
        let probe = cx.background_spawn({
            let workspace = workspace.clone();
            async move { worktree::inspect(&workspace) }
        });
        cx.spawn(async move |this, cx| {
            let info = probe.await;
            this.update(cx, |this, cx| {
                if let Some(slot) = this.worktree_cache.get_mut(&workspace) {
                    *slot = info;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn worktree_for(&self, workspace: &Path) -> Option<&WorktreeInfo> {
        self.worktree_cache.get(workspace).and_then(Option::as_ref)
    }

    pub(super) fn create_worktree_session(&mut self, project: PathBuf, cx: &mut Context<Self>) {
        self.notice = Some((t!("worktree-creating"), Color::Default));
        cx.notify();
        let create = cx.background_spawn(async move { worktree::create_worktree(&project) });
        cx.spawn(async move |this, cx| {
            let result = create.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(info) => {
                        let path = info.path.clone();
                        let branch = info.branch.clone();
                        this.worktree_cache.insert(path.clone(), Some(info));
                        this.add_workspace(path.clone(), cx);
                        this.save(cx);
                        this.start_chat(&path, None, cx);
                        this.notice =
                            Some((t!("worktree-created", branch = branch), Color::Success));
                    }
                    Err(error) => {
                        this.notice = Some((t!("worktree-failed", error = error), Color::Error));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn merge_worktree_back(&mut self, info: WorktreeInfo, cx: &mut Context<Self>) {
        self.notice = Some((t!("worktree-merging", branch = info.branch), Color::Default));
        cx.notify();
        let main_repo = info.main_repo.clone();
        let work = cx.background_spawn(async move { worktree::merge_back(&info) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(message) => {
                        this.notice = Some((message, Color::Success));
                        if this.diff_panel.read(cx).workspace() == Some(main_repo.as_path()) {
                            this.refresh_diff(cx);
                        }
                        if this.files_panel.read(cx).workspace() == Some(main_repo.as_path()) {
                            this.refresh_files(cx);
                        }
                    }
                    Err(error) => {
                        this.notice = Some((error, Color::Warning));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn delete_worktree(&mut self, info: WorktreeInfo, cx: &mut Context<Self>) {
        if self
            .workspaces
            .iter()
            .any(|entry| entry.path == info.path && entry.has_running_chat(cx))
        {
            self.notice = Some((t!("worktree-stop-before-remove"), Color::Warning));
            cx.notify();
            return;
        }
        let wt_path = info.path.clone();
        let branch = info.branch.clone();
        // Close open chats in this worktree first so no pi process holds its cwd open.
        self.remove_workspace(&wt_path, cx);
        self.worktree_cache.remove(&wt_path);
        let work = cx.background_spawn(async move { worktree::remove_worktree(&info) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.notice =
                            Some((t!("worktree-removed", branch = branch), Color::Success));
                    }
                    Err(error) => {
                        // Put workspace back in sidebar if git refused removal (e.g. dirty files).
                        this.add_workspace(wt_path.clone(), cx);
                        this.save(cx);
                        this.notice = Some((error, Color::Warning));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn render_worktree_badge(
        &self,
        workspace: &Path,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let info = self.worktree_for(workspace)?.clone();
        let branch_label = info.branch.clone();
        let colors = cx.theme().colors.clone();
        let open = self.worktree_menu.is_some();
        Some(
            h_flex()
                .id("titlebar-worktree-badge")
                .flex_none()
                .h(ui_px(22., cx))
                .px(px(7.))
                .gap(px(4.))
                .rounded(px(5.))
                .border_1()
                .border_color(colors.info.opacity(0.35))
                .bg(if open {
                    colors.element_selected
                } else {
                    colors.info_background
                })
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .tooltip(Tooltip::text(t!(
                    "worktree-badge-tooltip",
                    branch = info.branch,
                    repo = sessions::display_path(&info.main_repo)
                )))
                .on_mouse_down(MouseButton::Left, |_, window, _| {
                    window.prevent_default();
                })
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    if this.worktree_menu.is_some() {
                        this.worktree_menu = None;
                    } else {
                        let click = event.position();
                        this.worktree_menu = Some(WorktreeMenu {
                            info: info.clone(),
                            position: point(click.x, click.y + px(16.)),
                        });
                    }
                    cx.notify();
                }))
                .child(
                    Icon::new(IconName::Fork)
                        .size(IconSize::XSmall)
                        .color(Color::Accent),
                )
                .child(
                    Label::new(branch_label)
                        .size(LabelSize::XSmall)
                        .color(Color::Accent)
                        .monospace(),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_worktree_menu(
        &self,
        menu: &WorktreeMenu,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let info_merge = menu.info.clone();
        let info_remove = menu.info.clone();
        let item = |id: &'static str, icon: IconName, label: String, color: Color, cx: &App| {
            h_flex()
                .id(id)
                .h(ui_px(28., cx))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(Icon::new(icon).size(IconSize::XSmall).color(color))
                .child(Label::new(label).size(LabelSize::Small).color(color))
        };

        let view_diff = item(
            "wt-menu-diff",
            IconName::Diff,
            t!("worktree-view-changes"),
            Color::Default,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.worktree_menu = None;
            this.show_panel(PanelKind::Diff, cx);
        }));

        let merge = item(
            "wt-menu-merge",
            IconName::Fork,
            t!("worktree-merge-back"),
            Color::Default,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.worktree_menu = None;
            this.merge_worktree_back(info_merge.clone(), cx);
        }));

        let remove = item(
            "wt-menu-remove",
            IconName::Trash,
            t!("worktree-remove"),
            Color::Error,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.worktree_menu = None;
            this.delete_worktree(info_remove.clone(), cx);
        }));

        deferred(
            anchored().position(menu.position).child(
                v_flex()
                    .id("worktree-menu")
                    .w(px(240.))
                    .p(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.elevated_surface_background)
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.worktree_menu = None;
                        cx.notify();
                    }))
                    .child(view_diff)
                    .child(merge)
                    .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                    .child(remove),
            ),
        )
        .with_priority(1)
        .into_any_element()
    }
}
