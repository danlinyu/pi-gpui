# Pi GPUI

A native GUI for the [pi](https://github.com/earendil-works/pi) coding agent, written in Rust with [GPUI](https://www.gpui.rs), the UI framework behind Zed. No Electron, no webview. It runs the pi you already have over RPC, with the same models, extensions, skills and sessions you use in the terminal. For macOS, Linux and Windows.

The app takes about 25 MB on disk, its window is up in about 0.4 s, and it uses about 75 MB of memory at idle. Electron clients for pi take 0.5 to 1.1 s and 190 to 430 MB. Speed and memory were measured with 0.1.11 on an M1 Pro with no projects open, counting each app's own processes ([method and script](docs/BENCHMARKS.md)).

[![macOS 13+, Apple silicon and Intel](https://img.shields.io/badge/macOS-13%2B%20Apple%20silicon%20%C2%B7%20Intel%20(beta)-111?logo=apple&logoColor=white)](#install)
[![Linux x86_64 and arm64](https://img.shields.io/badge/Linux-x86__64%20%C2%B7%20arm64%20(beta)-111?logo=linux&logoColor=white)](#install)
[![Windows x86_64](https://img.shields.io/badge/Windows-x86__64%20(beta)-111?logo=windows&logoColor=white)](#install)
[![MIT](https://img.shields.io/badge/license-MIT-111)](LICENSE)

[Website](https://pi-gpui.dev) · [Download](https://github.com/bytesbay/pi-gpui/releases/latest) · [Plugins](docs/PLUGINS.md) · [中文](docs/README.zh-CN.md)

![Pi GPUI: sessions working in several projects, pi adding retries to a Rust client, and the change in the Changes panel](docs/demo.gif)

<sub>Model replies in this recording are scripted so the take is repeatable. The app, the file edits and the `cargo test` run are real.</sub>

## Install

**macOS** (Apple silicon and Intel, macOS 13 or newer)

```sh
brew install --cask bytesbay/tap/pi-gpui
```

Or download `Pi-GPUI-*-aarch64.zip` (Apple silicon) or `Pi-GPUI-*-x86_64.zip` (Intel) from [Releases](https://github.com/bytesbay/pi-gpui/releases) and move the app to Applications. Releases are signed with a Developer ID certificate and notarized by Apple.

The Intel build is in beta. So far it has run on one Intel machine, a Hackintosh on macOS Tahoe, where the app opens and a session starts. If you use it on an Intel Mac, tell us how it goes in [#4](https://github.com/bytesbay/pi-gpui/issues/4).

**Linux** (x86_64 and arm64, beta)

```sh
curl -fsSL https://pi-gpui.dev/install.sh | sh
```

The [script](site/install.sh) puts the app in `~/.local/pi-gpui.app`, links `~/.local/bin/pi-gpui` and adds a launcher entry. It needs no root. Or unpack `pi-gpui-*-linux-*.tar.gz` from [Releases](https://github.com/bytesbay/pi-gpui/releases) yourself. It runs on X11 and Wayland and needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36) and a Vulkan driver. See [Linux](#linux) for what differs from the Mac app.

**Windows** (x86_64, Windows 10 or newer, beta)

Download `pi-gpui-*-x86_64-windows.zip` from [Releases](https://github.com/bytesbay/pi-gpui/releases) and unpack it anywhere you can write, then run `pi-gpui.app\bin\pi-gpui.exe`. The build is not code-signed yet, so SmartScreen asks once; "More info" → "Run anyway". See [Windows](#windows) for what differs from the Mac app.

On every system the app updates itself: when a new version is downloaded, "Restart to update" appears in the title bar. It installs only downloads that carry the project's signature (see [Signing](#signing)). To decide yourself, set **Settings → App updates** (`auto_update` in `settings.json`) to "Ask first" (`ask`), which shows a new version with its changes and downloads it when you click, or to "Off" (`off`), which only looks when you use Check for Updates.

Needs pi 1.4 or newer within pi 1.x. The app finds pi in `PI_EXECUTABLE`, `PATH` or your login shell (so nvm installs work).

To move a session you started in the terminal into the app, add the `/gpui` command to pi:

```sh
pi install npm:pi-gpui
```

`/gpui` closes that pi and opens the same session in Pi GPUI. Other tools can do the same with a link: `open "pi-gpui://open?workspace=/path/to/project&session=/path/to/session.jsonl"` (the session is optional). On Linux and Windows pass the link to the app: `pi-gpui "pi-gpui://open?..."`, or just a folder: `pi-gpui /path/to/project`.

## It runs DOOM

Plugins can draw live views inside tool calls, in any language. [This one](examples/plugins/doom) gives pi a `doom` tool:

![DOOM running inside a pi tool call in Pi GPUI](docs/doom.gif)

## Features

- Projects and their pi sessions in a sidebar. Every open session runs its own pi, so switching never stops work.
- Slash commands: pi's extension commands, prompt templates and skills, plus `/compact`, `/tree`, `/fork`, `/clone`, `/model`, `/new`, `/name`, `/session`, `/copy`, `/export`.
- Shell commands from the message field, as in pi's terminal: `!command` runs in the project and pi sees its output with your next message, `!!command` keeps it to yourself. The field turns green and says which of the two it is.
- Skills anywhere in a message, and several at once: type `/` in the middle of a sentence to pick one. pi itself loads a skill only from `/skill:name` at the very start; for the others the app puts their instructions before your message, the same way.
- Side panels like Zed's docks: projects on the left; the project's files (colored by git status) and its git changes in a floating panel on the right. Right-click a panel's tab to move it to the other side; drag a panel's edge to resize it. Click a line number in the changes to write a comment on that line, then send all comments to pi at once. **Split** shows the old and the new lines side by side.
- A bar at the bottom with the model, how full its context is, and the limits of a ChatGPT or Claude plan. The [Usage limits plugin](examples/plugins/usage-limits) adds more providers. Plugins can also add their own section to the popover with the details, next to the model.
- File tabs from the Files panel: text with syntax colors and line numbers, Markdown with a Source/Preview toggle, and images or SVGs. Long lines wrap; switch Wrap off to scroll them sideways instead. A line under the tab shows the file size, the number of lines and characters and the line endings, or the size of an image. A tab reloads when the file changes on disk, and "Open in editor" is still there. Files named in the chat open the same way: click an `@file` mention or the path of a `read`, `write` or `edit` call, which goes to the line it read or changed; a folder is shown in the file manager. File tabs open in the main tab bar or, with "Side pane" in Settings, in a pane beside the chat; drag its edge to resize it. `⌘F` finds text in a file tab, with the same keys as find in the chat. Lines changed since the last commit are marked beside their numbers: green for added, yellow for changed, red where lines were deleted. `⌘F8` and `⌘⇧F8`, or a click on the count under the file, go from change to change. **Edit** turns a text file up to 100 KB into an editor, also on another machine: `⌘S` saves, `Tab` and `⇧Tab` indent. When pi changes the file meanwhile, the tab follows it, or asks when you have unsaved edits. Unsaved edits are still there after a restart.
- Session tree with keyboard navigation and branch summaries.
- Find in the open session (`⌘F`): every match is marked, `↩` and `⇧↩` (or `⌘G` and `⌘⇧G`) step through them and scroll to each one. With text selected, `⌘F` looks for that text, here and in file tabs.
- Search every session of every project (`⌘⇧F`), like Zed's project search: plain text or a regular expression, match case and whole words. Matching lines are grouped by session; `↩` or a click opens the session at that line. Your messages and pi's answers are searched, tool output is not.
- Type `@` in the message field to pick a file or folder of the project, like in pi's terminal. The message gets `@path` as text and pi reads the file with its tools. Picking a folder lets you keep typing inside it; a picked file is one unit, like a chip, so Backspace deletes it whole.
- Paste, drop or pick (`+`) files and images into the message field. They show up as chips in the text (hover an image to preview it) and are sent as paths, like in pi's terminal: a pasted image is saved to `$TMPDIR/pi-clipboard-*.png`, a file gets a temporary link. Images in messages and tool results are shown in the transcript.
- A message you have not sent stays with its session: it is there again, chips included, when you come back after closing the session or quitting the app. If the app quits before the first message of a new session, the next new session in that project continues the text.
- Fork from any message, or go back to it in the same session: hover a message for both buttons. Going back to your message puts it in the message field to edit; going back to an answer continues after it. It is `/tree` in one click, and the branch you leave stays in the tree.
- Copy a whole chat message: hover it and click the copy button at its top right, next to the time. Your messages are copied as text without attachments; pi's answers are copied as Markdown.
- A tool call that points to other pi sessions (a subagent's, for example) gets a button that opens them, if their project is in the sidebar; see [session links](docs/PLUGINS.md#session-links).
- Extension questions (`select`, `confirm`, `input`, `editor`) are asked inline in the transcript: pick with a click, digits or arrows, or type your own answer.
- pi on a server or another computer over ssh, as a project like any other. It goes on working when you close the laptop (beta). See [docs/REMOTE.md](docs/REMOTE.md).
- Plugins in any language: buttons, keybindings and status, tools for pi, and live views inside tool calls. [It runs DOOM](examples/plugins/doom). See [docs/PLUGINS.md](docs/PLUGINS.md).
- Per-session model and thinking level, without touching pi's defaults.
- pi setups: each project can run on a pi of its own, with its own agent folder (accounts, settings, extensions), for example one per Claude subscription. See [pi setups](#pi-setups).
- Log pi in to model providers from the app: Settings → Model providers, or `/login` in a chat. pi's own `pi auth login` does the sign-in (browser, device code or API key) and keeps the credentials; the app shows its prompts and never reads them.
- Markdown answers styled after Zed's agent panel, with syntax-highlighted code; all transcript text is selectable. A selection can run across the paragraphs, lists, code and tables of an answer, and a right click on it copies it as Markdown.
- A context ring next to the model: context used and when pi compacts, prompt cache hit rate and expiry, subscription plan limits, and token totals for the session.
- How fast an answer was written, in tokens per second: hover the answer, or open the context ring for the last one. Measured for answers written while the session is open.
- Compaction shown in the transcript with token counts and the summary.
- Command output streams into the transcript while it runs; the log button opens the full output, live or once the command ends, even past pi's 2,000-line cut.
- Nine built-in theme palettes with light and dark variants, plus your own themes (six colors are enough) and Zed themes.
- Scrollbars in the chat, the sidebar, Settings and the panels: drag the thumb, or click the track to jump there. They follow the system by default (on macOS they show while scrolling unless System Settings says otherwise); Settings can make them always or never visible.
- The interface in English, Simplified Chinese, Ukrainian, Belarusian, Polish, Russian, German, Spanish, French, Brazilian Portuguese and Japanese. It follows the system language, and a text file adds a language of your own; see [docs/LANGUAGES.md](docs/LANGUAGES.md).
- Sessions can be renamed, hidden, closed (⌘W stops their pi, the session stays) or deleted (to the Trash).
- Updates for pi and its extensions next to the pi version, with versions and whether this app supports the new pi. Applied with pi's own `pi update`, only when you click. Hover the pi version for a button that checks again.

## Keys

| Keys | Action |
|---|---|
| `⌘N` | New session |
| `⌘,` | Settings |
| `⌘O` | Add project |
| `⌘1` … `⌘9` | Switch to the n-th tab: a session, a file, the search or Settings (hold `⌘` to see numbers). Drag tabs to reorder them |
| hold `⌘` | Every project shows its `+` (new session), and a session row deletes in one click; on Windows and Linux hold `Ctrl` |
| `⌘⇧R` | Reload the open sessions of the project in view (fresh pi: picks up updated pi, extensions, skills and settings). `⌥⌘R` does it for every project, also those on other machines |
| `⌘+` / `⌘−` / `⌘0` | Bigger, smaller, or default text in the chat (messages and code together); saved in `settings.json`. The size of the rest of the interface is "Interface size" in Settings |
| `⌘B` / `⌘R` | Show or hide the left / right panel |
| `⌘⇧T` | Session tree |
| `⌘F` | Find in this session or file tab (`↩` / `⇧↩` next and previous match, `esc` closes) |
| `⌘⇧F` | Search sessions (`⌥⌘C` match case, `⌥⌘W` whole words, `⌥⌘X` regex) |
| `⌘⇧C` | Compact the context (also the button next to the context ring) |
| `⌘⇧M` | Model and thinking level |
| `⌘⇧E` | Expand or collapse step details |
| `↩` / `⇧↩` | Send / new line (sending while pi works steers it) |
| `⌥↩` | While pi works: queue the message, it is sent when pi is done. Queued messages can be edited, removed or sent at once above the message field |
| `↑` / `↓` | In an empty message field, step through your earlier messages in this session, as in pi's terminal |
| `Esc` | Stop the run |
| `/` | Command menu |

In the tree: `↑↓` move, `←→` jump between branches, `↩` go there, `⌥↩` go there and summarize the branch you leave, `⌘↩` fork from your message. The preview of the selected message under the list grows to a third of the tree; drag its top edge to make it taller or shorter.

On Linux and Windows `⌘` is `Ctrl` and `⌥` is `Alt`, with one exception: compact is `Ctrl+Alt+C`, because `Ctrl+Shift+C` copies the selection as it does in a terminal. On Windows `Alt+F4` quits.

## Settings

`~/Library/Application Support/pi-gpui/settings.json` (on Linux `~/.config/pi-gpui/settings.json`, on Windows `%APPDATA%\pi-gpui\settings.json`) is the source of truth. The app applies it as soon as it is saved, so you or a pi agent can edit it directly; the Settings page (`⌘,`) writes the same file and keeps its comments.

```jsonc
{
  "theme": "system",              // or "Nord", "system:nord", "Ayu Dark", or a custom theme
  "language": "system",           // or "en", "zh-CN", "uk", "be", "pl", "ru", "de", "es", "fr", "pt-BR", "ja", or your own
  "ui_font_family": ".SystemUIFont",
  "agent_font_size": 14,          // messages and answers
  "content_max_width": 820,       // widest the chat column gets, in pixels, or "full"
  "scrollbar": "system",          // "system" (macOS: as in System Settings; Windows, Linux: shown), "always", "never"
  "file_tabs": "tabs",            // "tabs" in the main tab bar, "pane" in a side pane next to the chat
  "send_key": "pi",               // what sends a message: "enter", "cmd-enter" (Enter is a new line then), or "pi" for the keys in pi's keybindings.json
  "status_bar": "show",           // the bar at the bottom with the model, its context and limits, or "hide"
  "buffer_font_family": "JetBrains Mono NL",  // code; bundled with the app
  "buffer_font_size": 12,
  "ui_font_scale": 1,             // size of the interface, 0.8 to 2; messages and code keep their own sizes
  "pi_setups": [                  // optional, see below
    { "name": "Work", "agent_dir": "~/.pi/work", "projects": ["~/code/acme"] },
  ],
}
```

`ui_font_scale` makes the interface bigger or smaller: its text, icons, and the rows and buttons that hold them. Change it with "Interface size" on the Settings page or in this file. Messages and code are not part of it: `agent_font_size` ("Message size") and `buffer_font_size` ("Code size") set their sizes, and `⌘+` / `⌘−` / `⌘0` change those two and leave the interface size as it is.

### pi setups

A setup says how pi runs for the projects in it: which pi executable, which agent folder (pi's accounts, settings, extensions and sessions), and extra environment variables and arguments. A project that is in no setup runs on the default one: the pi found on the system with its own agent folder (`PI_EXECUTABLE` and `PI_CODING_AGENT_DIR` still apply to it). Without `pi_setups` nothing changes.

Every open session still runs its own pi. Setups are listed under **Settings → pi setups**, where "New setup" adds one and its name, agent folder and pi can be edited. To move a project, right-click it in the sidebar, or click the setup's name next to it, and pick a setup; its open sessions restart on it. The sidebar shows the setup's name next to a project that is not on the default one and above the pi version at the bottom. `env` and `args` are set in the file:

```jsonc
"pi_setups": [
  { "name": "Work", "agent_dir": "~/.pi/work", "projects": ["~/code/acme"] },
  {
    "name": "Personal",
    "agent_dir": "~/.pi/personal",
    "executable": "/opt/pi/bin/pi",          // instead of the pi found on the system
    "env": { "HTTPS_PROXY": "http://proxy:3128" },
    "args": ["--no-mcp"],                     // added to the arguments of each session's pi
    "projects": ["~/code/blog"]
  }
]
```

The agent folder is passed to pi as `PI_CODING_AGENT_DIR`, so `pi --agent-dir ~/.pi/work` in a terminal sees the same accounts and sessions. A project keeps its old sessions in the list when it moves to another setup; new sessions are saved in the agent folder of its current setup.

Reloading is per project: `⌘⇧R` and the button on the project row restart the open sessions of that project with a freshly checked pi of its setup. `⌥⌘R` (File → Reload All Sessions) does it for every project, here and on other machines. For a single session, use Reload in its menu in the sidebar.

Two Claude subscriptions, for example: make a setup for each with its own agent folder, then log each one in, either in a terminal

```sh
pi --agent-dir ~/.pi/work auth login anthropic --no-browser
pi --agent-dir ~/.pi/personal auth login anthropic --no-browser
```

or under **Settings → Model providers**, after picking the setup next to "Accounts of". `/login` in a chat logs in the setup of that chat's project.

### Themes

Under **Settings → Appearance**, choose a built-in palette and select System, Light, or Dark. In `settings.json`, `"system"` follows the system appearance with Ayu, and `"Ayu Light"` and `"Ayu Dark"` select fixed variants. For other palettes, `"system:nord"` follows the system, `"light:nord"` and `"dark:nord"` select fixed variants, and `"Nord"` selects the dark variant when there is no custom theme with that name.

A theme is a JSON file in the `themes` folder next to `settings.json`; "New theme" on the Settings page creates one and opens it. Six colors are enough, the rest is derived from them. `style` overrides single colors with [Zed's theme keys](https://zed.dev/docs/themes), and a Zed theme file dropped into the folder works as is. Changes apply on save.

```jsonc
{
  "name": "Midnight",
  "background": "#14161b",
  "text": "#e3e1db",
  "accent": "#7aa2f7",
  "added": "#9ece6a",
  "removed": "#f7768e",
  "warning": "#e0af68",
  "style": { "panel.background": "#101216", "syntax": { "keyword": "#bb9af7" } },
}
```

### Languages

**Settings → Language** switches between English, Simplified Chinese, Ukrainian, Belarusian, Polish, Russian, German, Spanish, French, Brazilian Portuguese and Japanese, or follows the system. What pi and the model write stays as it is.

A language is a [Fluent](https://projectfluent.org) text file. "New language" on the Settings page writes one with the English texts into the `languages` folder next to `settings.json` and opens it; a file named after a built-in language (`ru.ftl`) changes single texts of it. Changes apply on save. [docs/LANGUAGES.md](docs/LANGUAGES.md) has the details, and how to send a translation.

## Compatibility

The app has its own version and supports a range of pi versions (`MIN_PI` and `TESTED_PI` in `src/pi.rs`). pi minors newer than the tested one still run, with an icon beside the version. Each release publishes `pi-compat.json`, and the updater only offers releases that support your pi and are [signed](#signing). The app updates pi only when you click.

Tree navigation needs something pi's RPC lacks, so the app passes a small extension of its own (`extensions/pi-gpui-bridge.ts`) to the pi processes it starts. Nothing is installed.

## Linux

The Linux app is the same code as the Mac app. What differs:

- The window draws its own frame and buttons where the desktop lets it (GNOME, most Wayland compositors); otherwise the window manager's title bar is used.
- There is no menu bar. Settings, Check for Updates and Quit are under `…` in the title bar.
- Shortcuts use `Ctrl` (see [Keys](#keys)); text fields follow the usual Linux keys (`Ctrl+←/→` by word, `Home`/`End`, `Ctrl+Backspace`).
- Settings, projects and plugins live in `~/.config/pi-gpui` (or `$XDG_CONFIG_HOME/pi-gpui`).
- Deleted sessions go to the Trash through `gio`, `kioclient` or `trash-put`; without any of them nothing is deleted.
- Pasting files copied in a file manager needs `wl-clipboard` (`wl-paste`) on Wayland or `xclip` on X11; without them only text and images paste.
- Copying with the mouse on Wayland uses `wl-clipboard` (`wl-copy`) when it is installed; without it the toolkit clipboard is used, which some compositors only accept after a recent key press.
- Only one app runs per user: starting `pi-gpui` again, with a folder or a `pi-gpui://` link, hands it to the running app.
- A copy that was not installed into a `pi-gpui.app` folder (a distro package, a `cargo build`) does not update itself.

So far it was tested on Ubuntu 24.04 on arm64 in a VM (GNOME on X11, and Wayland under Weston). Other desktops, real GPUs and the x86_64 build have not been tried yet, hence beta: please report what you see in [#5](https://github.com/bytesbay/pi-gpui/issues/5).

## Windows

The Windows app is the same code as the Mac app. What differs:

- The window hides the native title bar and draws its own, like the Linux app. Its minimize, maximize and close buttons behave like the system's, snap layouts on Windows 11 included.
- There is no menu bar. Settings, Check for Updates and Quit are under `…` in the title bar.
- Shortcuts use `Ctrl` and `Alt` (see [Keys](#keys)).
- Settings, projects and plugins live in `%APPDATA%\pi-gpui`; downloads in `%LOCALAPPDATA%\pi-gpui\cache`.
- Deleted sessions go to the Recycle Bin.
- Only one app runs per user: starting `pi-gpui` again, with a folder or a `pi-gpui://` link, hands it to the running app (a named pipe).
- The build is not code-signed yet, so SmartScreen warns the first time.
- `pi` installed with npm is found through `PATHEXT` (it is `pi.cmd`), and `pi auth login` runs in a ConPTY, the Windows pseudo-terminal.

So far the app was only started on Windows 10 and Windows 11; nobody has gone through every panel, and the self-update has not run against a real release yet. Hence beta: please report what you see in a new issue.

## Known limits

- A pi running in a terminal on the same session is not detected.
- Extension status lines, widgets and window titles (`setStatus`, `setWidget`, `setTitle`) are not shown yet. Extension questions (`select`, `confirm`, `input`, `editor`) work.

## Development

```sh
cargo run [-- /path/to/project]
cargo test && cargo clippy --all-targets
script/bundle.sh          # macOS: target/release/Pi GPUI Dev.app
script/bundle-linux.sh    # Linux: target/release/pi-gpui.app and the release tarball
script/bundle-windows.ps1 # Windows: target/release/pi-gpui.app and the release zip
script/release.sh       # tag the Cargo.toml version; CI builds and publishes the release
```

Rust 1.90 (pinned). On macOS you need Xcode; shaders compile at startup, so the Metal Toolchain is not needed. On Debian and Ubuntu `script/linux-deps.sh` installs the libraries the build needs (xkbcommon, Wayland, XCB, fontconfig, freetype); other distributions have the same ones under their own names. On Windows the "Desktop development with C++" workload of Visual Studio Build Tools and the Windows SDK are enough; release builds compile the HLSL shaders with the SDK's `fxc.exe`. The bundle scripts write `THIRD_PARTY_LICENSES.txt` with [cargo-about](https://github.com/EmbarkStudios/cargo-about) (`cargo install cargo-about --locked --features cli`); without it they skip that file outside CI. Set `PI_GPUI_PRETEND_VERSION=<older>` to try the update flow against a real release. A debug build also takes `PI_GPUI_UPDATE_URL=<url>`, a server that answers like `https://github.com/bytesbay/pi-gpui/releases`, and `PI_GPUI_UPDATE_KEY=<public key>`, the minisign key to trust instead of the app's.

On macOS a local build is its own app, `Pi GPUI Dev.app` with the id `dev.pi-gpui.dev`: it does not update itself, does not take `pi-gpui://` links, and keeps its own macOS permissions. macOS ties a permission such as Accessibility to the app's id and signature, and a local build has a new ad-hoc signature every time, so under the release's id it would break the installed app's permissions. Only a build signed with `SIGN_IDENTITY` (the release workflow) is `Pi GPUI.app`.

Working on the Linux app from a Mac: [docs/LINUX_VM.md](docs/LINUX_VM.md) describes a local VM with a desktop that can be built in, clicked and screenshotted from the command line.

### Signing

Releases are signed with a Developer ID certificate and notarized, so Gatekeeper opens them without a warning. The release workflow needs these repository secrets:

| Secret | What |
| --- | --- |
| `MACOS_CERTIFICATE_P12` | Developer ID Application certificate with its private key, exported as .p12, base64 (`base64 -i cert.p12 \| pbcopy`) |
| `MACOS_CERTIFICATE_PASSWORD` | the password set when exporting the .p12 |
| `APPLE_API_KEY_P8` | App Store Connect API key (.p8 file contents), role Developer |
| `APPLE_API_KEY_ID` | that key's ID |
| `APPLE_API_ISSUER_ID` | the Issuer ID shown above the keys list |
| `UPDATE_SIGNING_KEY` | [minisign](https://jedisct1.github.io/minisign/) secret key that signs the hashes of the release (see below) |

To sign and notarize locally:

```sh
xcrun notarytool store-credentials pi-gpui   # once; asks for the API key or an app-specific password
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" script/bundle.sh
NOTARY_PROFILE=pi-gpui script/notarize.sh
```

Every release also has `SHA256SUMS`, its version and the SHA-256 of each asset, and `SHA256SUMS.minisig`, a minisign signature of that file made by the last job of the release workflow (`script/sign-release.sh`). The app installs an update, on macOS, Linux and Windows, only when that signature is made with the key in [assets/update-signing.pub](assets/update-signing.pub), is for that version, and the download is the file it lists. On macOS the app also has to carry the Developer ID signature of this project, checked before the update is staged and again before it replaces the running app. To check a download yourself, put it next to the two files and run:

```sh
minisign -V -p update-signing.pub -m SHA256SUMS
shasum -a 256 --ignore-missing -c SHA256SUMS   # Linux: sha256sum
```

A new key comes from `minisign -G -W -p new.pub -s new.key`. Installed apps know only the old one, so release a version that has both in `PUBLIC_KEYS` (`src/release_signature.rs`), signed with the old key, before the secret is replaced.

Docs: [principles](docs/APP_PRINCIPLES.md), [GPUI practices](docs/GPUI_STYLE_GUIDE.md), [plugins](docs/PLUGINS.md), [other machines](docs/REMOTE.md).

The app bundles [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) (SIL Open Font License 1.1, `assets/fonts/OFL.txt`).

## Related projects

[docs/RELATED_PROJECTS.md](docs/RELATED_PROJECTS.md)

## License

MIT, see [LICENSE](LICENSE).
