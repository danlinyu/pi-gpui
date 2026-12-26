//! Setups on other machines in the interface: a group per setup in the
//! sidebar with the state of its connection, the choice of a folder there,
//! and their section on the Settings page. See `crate::setups`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use futures::StreamExt as _;
use gpui::{AnyElement, Context, ElementId, SharedString, Task, Window, div, px};

use super::{
    HubView, InstallationState, Reload, SETTINGS_FIELD_CONTEXT, SessionRow, WorkspaceEntry,
};
use crate::machine::{self, Link};
use crate::pi::{self, CheckError};
use crate::remote_path;
use crate::sessions;
use crate::settings::{self, Settings};
use crate::setups::{self, PiSetup, SetupKey};
use crate::text_input::TextInput;
use crate::ui::prelude::*;

const FIELDS: [&str; 4] = ["name", "host", "agent_dir", "executable"];
fn field_key(setup: &str, field: &str) -> String {
    format!("remote\n{setup}\n{field}")
}

impl HubView {
    /// Keeps a connection to every machine and hears when it changes.
    pub(super) fn watch_machines(&mut self, cx: &mut Context<Self>) {
        let hosts: Vec<String> = Settings::get(cx)
            .remote_setups
            .iter()
            .filter_map(|setup| setup.launch.host.clone())
            .collect();
        self.machine_watches.retain(|host, _| hosts.contains(host));
        for host in hosts {
            if self.machine_watches.contains_key(&host) {
                continue;
            }
            let mut changes = machine::get(&host).watch();
            let watch = cx.spawn({
                let host = host.clone();
                async move |this, cx| {
                    while changes.next().await.is_some() {
                        let updated = this.update(cx, |this, cx| this.link_changed(&host, cx));
                        if updated.is_err() {
                            return;
                        }
                    }
                }
            });
            self.machine_watches.insert(host, watch);
        }
    }

    /// The connection changed, or what a pi there does.
    fn link_changed(&mut self, host: &str, cx: &mut Context<Self>) {
        self.list_settled_sessions(host, cx);
        let link = machine::get(host).link();
        let before = self.links.insert(host.to_string(), link.clone());
        if link == Link::Connected && before.as_ref() != Some(&link) {
            let at_home = |path: &Path| {
                remote_path::split(path)
                    .is_some_and(|(there, path)| there == host && path.starts_with("~"))
            };
            if self.workspaces.iter().any(|entry| at_home(&entry.path)) {
                // What was asked for before the home folder was known.
                if let Some((project, _)) = &mut self.pending_open
                    && at_home(project)
                {
                    let there = remote_path::there(project).display().to_string();
                    *project = remote_path::join(host, machine::expand_home(host, &there));
                }
                let unfolded: Vec<PathBuf> = self
                    .workspaces
                    .iter()
                    .filter(|entry| entry.expanded && at_home(&entry.path))
                    .map(|entry| remote_path::there(&entry.path).display().to_string())
                    .map(|path| remote_path::join(host, machine::expand_home(host, &path)))
                    .collect();
                self.expanded_elsewhere.extend(unfolded);
                settings::reload(cx);
            }
            let keys: Vec<SetupKey> = Settings::get(cx)
                .remote_setups
                .iter()
                .filter(|setup| setup.launch.host.as_deref() == Some(host))
                .map(|setup| Some(setup.name.clone()))
                .collect();
            for key in keys {
                let failed = matches!(
                    self.installation_of(&key),
                    InstallationState::Failed(
                        CheckError::Unreachable { .. } | CheckError::NotFoundThere { .. }
                    )
                );
                if failed {
                    self.check_setup(key, cx);
                }
            }
            let listed: Vec<PathBuf> = self
                .workspaces
                .iter()
                .filter(|entry| entry.expanded && remote_path::host(&entry.path) == Some(host))
                .map(|entry| entry.path.clone())
                .collect();
            for project in listed {
                self.load_sessions(&project, cx);
            }
            let in_view = self
                .viewed_project(cx)
                .is_some_and(|project| remote_path::host(&project) == Some(host));
            if in_view {
                self.refresh_visible_panels(cx);
            }
        }
        cx.notify();
    }

    /// A pi without a tab here is done: its session has a new age now, and
    /// one that was closed right after its first message has a file.
    fn list_settled_sessions(&mut self, host: &str, cx: &mut Context<Self>) {
        let working: HashSet<PathBuf> = machine::get(host)
            .activities()
            .into_iter()
            .filter(|(_, activity)| activity.running)
            .map(|(session, _)| remote_path::join(host, session))
            .collect();
        let before = self
            .working_elsewhere
            .insert(host.to_string(), working.clone())
            .unwrap_or_default();
        let settled: Vec<&PathBuf> = before.difference(&working).collect();
        let changed: Vec<PathBuf> = self
            .workspaces
            .iter()
            .filter(|entry| {
                settled.iter().any(|session| {
                    entry.sessions.iter().any(|listed| listed.path == **session)
                        || self
                            .left_sessions
                            .iter()
                            .any(|left| left.workspace == entry.path && left.file == **session)
                })
            })
            .map(|entry| entry.path.clone())
            .collect();
        for project in changed {
            self.load_sessions(&project, cx);
        }
    }

    /// What pi does in the sessions of a project that have no tab here.
    pub(super) fn activity_without_tab(
        &self,
        entry: &WorkspaceEntry,
        cx: &gpui::App,
    ) -> machine::Activity {
        let mut all = machine::Activity::default();
        let Some(host) = remote_path::host(&entry.path) else {
            return all;
        };
        for (session, activity) in machine::get(host).activities() {
            let session = remote_path::join(host, session);
            let here = entry.sessions.iter().any(|listed| listed.path == session)
                || self
                    .left_sessions
                    .iter()
                    .any(|left| left.workspace == entry.path && left.file == session);
            let open = entry
                .chats
                .iter()
                .any(|chat| chat.view.read(cx).session_file() == Some(session.as_path()));
            if here && !open {
                all.running |= activity.running;
                all.asks |= activity.asks;
            }
        }
        all
    }

    /// Ends the pi of a session on another machine, asking first while it
    /// works. Its tab, if it has one, closes.
    pub(super) fn confirm_stop(
        &mut self,
        row: SessionRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((host, session)) = row
            .file
            .as_deref()
            .and_then(remote_path::split)
            .map(|(host, session)| (host.to_string(), session))
        else {
            return;
        };
        let working = match &row.open_chat {
            Some(view) => view.read(cx).is_running(),
            None => machine::get(&host)
                .activity(&session)
                .is_some_and(|activity| activity.running || activity.asks),
        };
        let answer = working.then(|| {
            window.prompt(
                gpui::PromptLevel::Warning,
                &t!(
                    "hub-stop-question",
                    title = sessions::one_line(&row.title, 60)
                ),
                Some(&t!("hub-restart-about")),
                &[t!("hub-stop").as_str(), t!("hub-cancel").as_str()],
                cx,
            )
        });
        cx.spawn(async move |this, cx| {
            if let Some(answer) = answer
                && answer.await.ok() != Some(0)
            {
                return;
            }
            let closed = this.update(cx, |this, cx| {
                if let Some(view) = &row.open_chat {
                    this.close_chat(view, false, cx);
                }
            });
            if closed.is_err() {
                return;
            }
            let stopped = cx
                .background_spawn(async move { machine::get(&host).stop_session(&session) })
                .await;
            this.update(cx, |this, cx| {
                if let Err(error) = stopped {
                    this.notice = Some((error.to_string(), Color::Error));
                }
                this.load_sessions(&row.workspace, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Something about a machine spins: its connection or a list of folders.
    pub(super) fn machines_are_busy(&self) -> bool {
        self.folder_picker
            .as_ref()
            .is_some_and(|picker| picker.is_loading())
            || self.machine_watches.keys().any(|host| {
                matches!(
                    machine::get(host).link(),
                    Link::Connecting | Link::Installing
                )
            })
    }

    /// The projects of remote setups are kept in the settings, not in the
    /// app's state: a version that does not know them must not see them.
    pub(super) fn sync_remote_projects(&mut self, cx: &mut Context<Self>) {
        let wanted: Vec<PathBuf> = Settings::get(cx)
            .remote_setups
            .iter()
            .flat_map(|setup| setup.projects.iter().cloned())
            .collect();
        let gone: Vec<PathBuf> = self
            .workspaces
            .iter()
            .filter(|entry| remote_path::is_remote(&entry.path) && !wanted.contains(&entry.path))
            .map(|entry| entry.path.clone())
            .collect();
        for project in gone {
            self.close_workspace(&project, cx);
        }
        for project in &wanted {
            if self.entry_mut(project).is_none() {
                let expanded = self.expanded_elsewhere.contains(project);
                self.workspaces
                    .push(WorkspaceEntry::new(project.clone(), expanded));
                if expanded {
                    self.load_sessions(project, cx);
                }
            }
        }
        // Local ones first, then in the order of the settings.
        self.workspaces.sort_by_key(|entry| {
            wanted
                .iter()
                .position(|project| *project == entry.path)
                .map_or(0, |position| position + 1)
        });
    }

    fn write_remote_setups(&mut self, setups: &[PiSetup], cx: &mut Context<Self>) {
        settings::set(cx, "remote_setups", setups::remote_to_json(setups));
    }

    pub(super) fn remove_remote_project(&mut self, project: &Path, cx: &mut Context<Self>) {
        let mut setups = Settings::get(cx).remote_setups.clone();
        for setup in &mut setups {
            setup.projects.retain(|listed| listed != project);
        }
        self.write_remote_setups(&setups, cx);
    }

    /// Whether two projects are in the same group of the sidebar.
    pub(super) fn same_group(&self, left: &Path, right: &Path, cx: &gpui::App) -> bool {
        let group =
            |project: &Path| remote_path::is_remote(project).then(|| self.setup_key(project, cx));
        group(left) == group(right)
    }

    /// Writes the order of the projects back after a drag.
    pub(super) fn save_remote_order(&mut self, cx: &mut Context<Self>) {
        let order: Vec<PathBuf> = self
            .workspaces
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        let before = Settings::get(cx).remote_setups.clone();
        let mut setups = before.clone();
        for setup in &mut setups {
            setup
                .projects
                .sort_by_key(|project| order.iter().position(|path| path == project));
        }
        if setups != before {
            self.write_remote_setups(&setups, cx);
        }
    }

    // The sidebar.

    /// The header of a remote setup and its projects.
    pub(super) fn render_remote_groups(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let setups = Settings::get(cx).remote_setups.clone();
        let mut elements = Vec::new();
        for setup in &setups {
            elements.push(self.render_group_header(setup, cx));
            for (index, entry) in self.workspaces.iter().enumerate() {
                if setup.projects.contains(&entry.path) {
                    elements.push(self.render_workspace(index, entry, cx));
                }
            }
            if setup.projects.is_empty() {
                elements.push(
                    div()
                        .id(ElementId::Name(
                            format!("remote-empty:{}", setup.name).into(),
                        ))
                        .px(px(12.))
                        .py(px(4.))
                        .child(
                            Label::new(t!("remote-no-projects"))
                                .size(LabelSize::Small)
                                .color(Color::Placeholder),
                        )
                        .into_any_element(),
                );
            }
        }
        elements
    }

    fn render_group_header(&self, setup: &PiSetup, cx: &mut Context<Self>) -> AnyElement {
        let host = setup.launch.host.clone().unwrap_or_default();
        let link = machine::get(&host).link();
        let failed = match self.installation_of(&Some(setup.name.clone())) {
            InstallationState::Failed(error) if link == Link::Connected => Some(error.to_string()),
            _ => None,
        };
        let (state, tooltip): (AnyElement, String) = match (&link, failed) {
            (Link::Connected, Some(error)) => {
                (Indicator::dot(Color::Error).into_any_element(), error)
            }
            (Link::Connected, None) => (
                Indicator::dot(Color::Success).into_any_element(),
                t!("remote-connected", host = host),
            ),
            (Link::Connecting, _) => (
                Spinner::new().size(IconSize::XSmall).into_any_element(),
                t!("remote-connecting", host = host),
            ),
            (Link::Installing, _) => (
                Spinner::new().size(IconSize::XSmall).into_any_element(),
                t!("remote-installing", host = host),
            ),
            (Link::Lost(reason), _) => (
                Indicator::dot(Color::Warning).into_any_element(),
                t!("machine-not-connected", host = host, reason = reason),
            ),
        };
        let lost = matches!(link, Link::Lost(_));
        let name = setup.name.clone();
        let key = Some(name.clone());
        let reloading = matches!(self.installation_of(&key), InstallationState::Checking)
            || self.update_work(&key).is_some()
            || setup
                .projects
                .iter()
                .any(|project| self.reloading.contains(project));
        let actions = h_flex()
            .gap(px(2.))
            // As on a project: a fresh pi for the open sessions, and a new
            // look at its version and updates.
            .when(!lost, |this| {
                this.child(
                    IconButton::new(
                        ElementId::Name(format!("remote-reload:{name}").into()),
                        IconName::Refresh,
                    )
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .loading(reloading)
                    .tooltip(Tooltip::text(t!("remote-reload")))
                    .on_click(cx.listener({
                        let key = key.clone();
                        move |this, _, window, cx| {
                            this.reload(Reload::Setup(key.clone()), window, cx)
                        }
                    })),
                )
            })
            .when(lost, |this| {
                this.child(
                    IconButton::new(
                        ElementId::Name(format!("remote-retry:{name}").into()),
                        IconName::Refresh,
                    )
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("remote-retry")))
                    .on_click({
                        let host = host.clone();
                        move |_, _, _| machine::get(&host).retry()
                    }),
                )
            })
            .child(
                IconButton::new(
                    ElementId::Name(format!("remote-add:{name}").into()),
                    IconName::Plus,
                )
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(t!("remote-add-project")))
                .on_click(cx.listener({
                    let name = name.clone();
                    move |this, _, window, cx| this.pick_folder(&name, window, cx)
                })),
            );
        div()
            .pt(px(10.))
            .child(
                ListItem::new(ElementId::Name(format!("remote-group:{name}").into()))
                    .start_slot(
                        Icon::new(IconName::Server)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(name.clone())
                            .size(LabelSize::Small)
                            .color(Color::Muted)
                            .truncate(),
                    )
                    .children((link == Link::Connected).then(|| {
                        div()
                            .ml_auto()
                            .flex_none()
                            .child(self.render_machine_button(&key, cx))
                    }))
                    .end_slot(state)
                    .end_hover_slot(actions)
                    // It would cover the popover of an update.
                    .when(self.update_popover.is_none(), |this| {
                        this.tooltip(Tooltip::text(tooltip))
                    }),
            )
            .into_any_element()
    }

    /// A fresh pi for the sessions on other machines that go on without a tab
    /// and have nothing to do: they would keep the old pi, extensions and
    /// settings. `reload`: the person asked for a reload, so an older host
    /// program is replaced too. The task ends when the machines can be asked
    /// again; the sessions start after that.
    pub(super) fn renew_idle_elsewhere(
        &self,
        projects: &[PathBuf],
        reload: bool,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let mut machines: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for project in projects {
            if let Some((host, path)) = remote_path::split(project) {
                machines.entry(host.to_string()).or_default().push(path);
            }
        }
        if machines.is_empty() {
            return Task::ready(());
        }
        let work: Vec<_> = machines
            .into_iter()
            .map(|(host, folders)| {
                cx.background_spawn(async move {
                    let machine = machine::get(&host);
                    let stopped = machine.stop_idle(&folders);
                    if reload {
                        machine.replace_host();
                    }
                    (host, stopped)
                })
            })
            .collect();
        cx.spawn(async move |this, cx| {
            for (host, stopped) in futures::future::join_all(work).await {
                this.update(cx, |this, cx| this.start_again(&host, stopped, cx))
                    .ok();
            }
        })
    }

    /// Starts pi for sessions that go on without a tab here.
    fn start_again(&self, host: &str, sessions: Vec<(PathBuf, PathBuf)>, cx: &mut Context<Self>) {
        let mut by_setup: HashMap<SetupKey, Vec<(PathBuf, PathBuf)>> = HashMap::new();
        for (folder, session) in sessions {
            let project = remote_path::join(host, folder);
            by_setup
                .entry(self.setup_key(&project, cx))
                .or_default()
                .push((project, remote_path::join(host, session)));
        }
        for (key, sessions) in by_setup {
            let launch = Settings::get(cx).launch(&key);
            let start = cx.background_spawn(async move {
                let installation =
                    pi::check_installation(&launch).map_err(|error| error.to_string())?;
                for (project, session) in sessions {
                    let (process, _) = pi::spawn_pi(&installation, &project, Some(&session), &[])
                        .map_err(|error| error.to_string())?;
                    process.go_on();
                }
                Ok::<_, String>(())
            });
            cx.spawn(async move |this, cx| {
                if let Err(error) = start.await {
                    this.update(cx, |this, cx| {
                        this.notice = Some((error, Color::Error));
                        cx.notify();
                    })
                    .ok();
                }
            })
            .detach();
        }
    }

    /// Before the project in the title bar: the machine it is on.
    pub(super) fn render_machine_crumb(
        &self,
        project: &Path,
        cx: &gpui::App,
    ) -> Option<AnyElement> {
        let host = remote_path::host(project)?;
        let name = self
            .setup_key(project, cx)
            .unwrap_or_else(|| host.to_string().into());
        Some(
            h_flex()
                .flex_none()
                .gap(px(6.))
                .child(
                    Icon::new(IconName::Server)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
                .child(Label::new(name).size(LabelSize::Small).color(Color::Muted))
                .child(
                    Icon::new(IconName::ChevronRight)
                        .size(IconSize::XSmall)
                        .color(Color::Placeholder),
                )
                .into_any_element(),
        )
    }

    pub(super) fn add_remote_project(
        &mut self,
        name: &SharedString,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        self.expanded_elsewhere.insert(path.clone());
        let mut setups = Settings::get(cx).remote_setups.clone();
        if setups.iter().any(|setup| setup.projects.contains(&path)) {
            // It is there already: show it.
            if let Some(entry) = self.entry_mut(&path) {
                entry.expanded = true;
            }
            self.load_sessions(&path, cx);
            return;
        }
        if let Some(setup) = setups.iter_mut().find(|setup| setup.name == *name) {
            setup.projects.push(path);
            self.write_remote_setups(&setups, cx);
        }
    }

    // The Settings page.

    pub(super) fn ensure_remote_fields(&mut self, cx: &mut Context<Self>) {
        let setups = Settings::get(cx).remote_setups.clone();
        let Some(page) = &mut self.settings_page else {
            return;
        };
        let wanted: Vec<String> = setups
            .iter()
            .flat_map(|setup| FIELDS.map(|field| field_key(&setup.name, field)))
            .collect();
        page.remote_fields.retain(|key, _| wanted.contains(key));
        for setup in &setups {
            for field in FIELDS {
                let path = |path: &Option<PathBuf>| {
                    path.as_ref()
                        .map(|path| path.display().to_string())
                        .unwrap_or_default()
                };
                let (value, placeholder) = match field {
                    "name" => (setup.name.to_string(), t!("setups-field-name")),
                    "host" => (
                        setup.launch.host.clone().unwrap_or_default(),
                        "me@example.com".to_string(),
                    ),
                    "agent_dir" => (path(&setup.launch.agent_dir), "~/.pi/agent".to_string()),
                    _ => (
                        path(&setup.launch.executable),
                        t!("remote-field-pi-placeholder"),
                    ),
                };
                let input = page
                    .remote_fields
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

    fn commit_remote_field(
        &mut self,
        setup: &SharedString,
        field: &'static str,
        cx: &mut Context<Self>,
    ) {
        let input = self
            .settings_page
            .as_ref()
            .and_then(|page| page.remote_fields.get(&field_key(setup, field)));
        let Some(text) = input.map(|input| input.read(cx).text().trim().to_string()) else {
            return;
        };
        let taken = Settings::get(cx)
            .all_setups()
            .any(|other| other.name != *setup && other.name.eq_ignore_ascii_case(&text));
        let mut setups = Settings::get(cx).remote_setups.clone();
        let Some(edited) = setups.iter_mut().find(|other| other.name == *setup) else {
            return;
        };
        let before = edited.clone();
        let path = (!text.is_empty()).then(|| PathBuf::from(&text));
        match field {
            "name" if !text.is_empty() && !taken => edited.name = text.into(),
            "host" if setups::is_host(&text) => {
                // The folders are taken along: a machine that got another
                // address still has them.
                for project in &mut edited.projects {
                    *project = remote_path::join(&text, remote_path::there(project));
                }
                edited.launch.host = Some(text);
            }
            "agent_dir" => edited.launch.agent_dir = path,
            "executable" => edited.launch.executable = path,
            _ => {}
        }
        if *edited == before {
            self.ensure_remote_fields(cx);
            return;
        }
        if self.providers_setup.as_ref() == Some(setup) {
            self.providers_setup = Some(edited.name.clone());
        }
        self.write_remote_setups(&setups, cx);
    }

    fn add_remote_setup(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self
            .settings_page
            .as_ref()
            .map(|page| page.new_host.clone())
        else {
            return;
        };
        let host = input.read(cx).text().trim().to_string();
        if !setups::is_host(&host) {
            return;
        }
        // "mini", then "mini 2" for a second pi on the same machine.
        let name = (1..)
            .map(|number| match number {
                1 => host.clone(),
                _ => format!("{host} {number}"),
            })
            .find(|name| {
                !Settings::get(cx)
                    .all_setups()
                    .any(|setup| setup.name.eq_ignore_ascii_case(name))
            })
            .unwrap_or_default();
        let mut setup = PiSetup {
            name: name.into(),
            ..PiSetup::default()
        };
        setup.launch.host = Some(host);
        let mut setups = Settings::get(cx).remote_setups.clone();
        setups.push(setup);
        input.update(cx, |input, cx| input.set_text(String::new(), cx));
        self.write_remote_setups(&setups, cx);
    }

    fn remove_remote_setup(&mut self, name: &SharedString, cx: &mut Context<Self>) {
        let working = self.workspaces.iter().any(|entry| {
            self.setup_key(&entry.path, cx).as_ref() == Some(name)
                && (entry.has_running_chat(cx) || self.activity_without_tab(entry, cx).running)
        });
        if working {
            self.notice = Some((t!("hub-remove-while-running"), Color::Warning));
            cx.notify();
            return;
        }
        let mut setups = Settings::get(cx).remote_setups.clone();
        setups.retain(|setup| setup.name != *name);
        self.write_remote_setups(&setups, cx);
    }

    /// The section about other machines on the Settings page.
    pub(super) fn render_remote_setups(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let setups = Settings::get(cx).remote_setups.clone();
        let mut rows: Vec<AnyElement> = vec![
            div()
                .py(px(12.))
                .child(
                    Label::new(t!("remote-about"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element(),
        ];
        let Some(page) = &self.settings_page else {
            return rows;
        };
        for (index, setup) in setups.iter().enumerate() {
            let host = setup.launch.host.clone().unwrap_or_default();
            let count = t!("setups-projects", count = setup.projects.len());
            let (text, color) = match (
                machine::get(&host).link(),
                self.installation_of(&Some(setup.name.clone())),
            ) {
                (Link::Connecting, _) => (t!("remote-connecting", host = host), Color::Muted),
                (Link::Installing, _) => (t!("remote-installing", host = host), Color::Muted),
                (Link::Lost(reason), _) => (
                    t!("machine-not-connected", host = host, reason = reason),
                    Color::Warning,
                ),
                (_, InstallationState::Checking) => (t!("setup-checking-pi"), Color::Muted),
                (_, InstallationState::Ready(installation)) => (
                    format!("pi {} · {count}", installation.version),
                    Color::Muted,
                ),
                (_, InstallationState::Failed(error)) => (error.to_string(), Color::Warning),
            };
            let field = |name: &'static str, label: String, cx: &mut Context<Self>| {
                let setup_name = setup.name.clone();
                let input = page
                    .remote_fields
                    .get(&field_key(&setup.name, name))
                    .cloned();
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(3.))
                    .child(
                        Label::new(label)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(
                        div()
                            .w_full()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .key_context(SETTINGS_FIELD_CONTEXT)
                            .on_action(cx.listener({
                                let setup_name = setup_name.clone();
                                move |this, _: &crate::chat::Submit, _, cx| {
                                    this.commit_remote_field(&setup_name, name, cx)
                                }
                            }))
                            .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                                this.commit_remote_field(&setup_name, name, cx)
                            }))
                            .children(input),
                    )
            };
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
                            .child(field("name", t!("setups-field-name"), cx))
                            .child(field("host", t!("remote-field-host"), cx))
                            .child(
                                IconButton::new(("remove-remote", index), IconName::Trash)
                                    .icon_size(IconSize::XSmall)
                                    .tooltip(Tooltip::text(t!("setups-remove")))
                                    .on_click(cx.listener({
                                        let name = setup.name.clone();
                                        move |this, _, _, cx| this.remove_remote_setup(&name, cx)
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(field("agent_dir", t!("setups-field-agent-dir"), cx))
                            .child(field("executable", t!("setups-field-pi"), cx)),
                    )
                    .child(Label::new(text).size(LabelSize::Small).color(color))
                    .into_any_element(),
            );
        }
        rows.push(
            h_flex()
                .py(px(12.))
                .gap(px(8.))
                .child(
                    div()
                        .w(px(240.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.editor_background)
                        .key_context(SETTINGS_FIELD_CONTEXT)
                        .on_action(cx.listener(|this, _: &crate::chat::Submit, _, cx| {
                            this.add_remote_setup(cx)
                        }))
                        .child(page.new_host.clone()),
                )
                .child(
                    Button::new("new-remote-setup", t!("remote-new"))
                        .icon(IconName::Plus)
                        .on_click(cx.listener(|this, _, _, cx| this.add_remote_setup(cx))),
                )
                .into_any_element(),
        );
        rows
    }
}
