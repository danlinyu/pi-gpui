# pi on another machine

Pi GPUI can run pi on a server or another computer and show it like a local project. pi goes on working there when you close the app, the laptop sleeps or the network is gone; the app picks the session up again when it is back.

This is new and in beta. It was tested with a Mac mini and an Ubuntu 24.04 VM (arm64).

## Setting it up

You need:

- a machine with macOS or Linux (x86_64 or arm64) that you can reach with `ssh` **without a password**: a key in `~/.ssh` or in an agent. Try `ssh <host>` in a terminal once, which also confirms the key of the server;
- pi on that machine, logged in to a provider (the app can do that too), and `git` for the Changes panel.

Then add the machine in Settings → Other machines. The address is what you would type after `ssh`: `me@example.com` or a name from `~/.ssh/config`, where port, key and jump hosts are set. Add projects with the `+` on the machine's name in the sidebar.

In `settings.json` it looks like this:

```jsonc
"remote_setups": [
  { "name": "Server", "host": "server", "projects": ["~/code/site"] },
  // A second pi on the same machine, with its own accounts.
  { "name": "Server, work", "host": "server", "agent_dir": "~/.pi/work", "projects": ["~/code/api"] }
]
```

`agent_dir`, `executable`, `env` and `args` work as in `pi_setups`, with paths of that machine.

## What happens there

On the first connection the app copies a program of about 2 MB, `pi-gpui-host`, to `~/.pi-gpui` on that machine. It needs no root, opens no port and is reached only through ssh. It starts pi, keeps it running, and answers questions about files, git and sessions. When nothing runs and nobody is connected for 10 minutes it ends.

- Closing a tab, closing the app, sleep and a lost network do not stop pi. To stop it, use the button on the session in the sidebar, or "Stop pi" in its menu.
- In the sidebar a session has a spinner while pi works in an open tab, a green dot while it works without one, and an orange dot when it waits for your answer. Grey: pi is on and has nothing to do.
- pi stays on until you stop it, also when it has nothing to do and nothing is connected, so schedules and timers of extensions keep running. Only a new session nobody wrote in ends by itself after 30 minutes. After a restart of the machine open the session again.
- Every message has a number, so after a lost connection nothing is missing and nothing is sent twice.
- The button with the pi version on a machine's row opens its panel: how many sessions work, wait for you or are idle, the system, load, memory and free disk, and the updates of pi and its extensions there. The numbers are read while the panel is open, not in the background.
- `⌥⌘R` reloads pi in every project, here and on every machine; the button on a machine's row does it for that machine. Work in progress is only stopped after you confirm.
- When you come back and pi has stopped meanwhile, the app starts it again in the same session. If the server was restarted in the middle of its work, the chat says so; tell pi to go on.
- A session is open in one window at a time. Opening it on a second computer takes it over. A pi you start in a terminal there does not know about this, so do not use one session in both at once.
- Files you attach are copied to `~/.pi-gpui/uploads` and deleted after 30 days.

To remove everything, delete `~/.pi-gpui` on that machine. Sessions and accounts are pi's own and stay.

## Not there yet

- Servers with Windows, and ssh with a password.
- Plugins' tools for pi: plugins run on your computer, so pi elsewhere does not get them.
- "Open in editor" opens a remote file in Zed only.

## For development

The program is in `crates/host`; `src/protocol.rs` there describes how the two talk, `src/machine.rs` in the app is the other side. `script/host-programs.sh` builds it for every system on a Mac. Inside the app a remote path is `/ssh:<host>:/path`, and code about projects goes through `src/place.rs`, which decides where to look.
