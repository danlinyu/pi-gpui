# App plugins

Plugins are the main way to extend Pi GPUI. New interface features that the agent does not need are built as plugins too, so the API gets tested by its own authors.

## What goes where

| Need | Extend with | Runs in |
|---|---|---|
| Tools, agent commands, models, context | a pi extension | the pi process |
| Input, buttons, status, panels, custom UI | an app plugin | the plugin's own process |
| Themes, grammars, icons | data in a plugin (planned) | the app |

An app plugin does not depend on pi sessions: it works with no session open and while the agent is busy.

## How a plugin works

A plugin is a folder with `plugin.json` and a program written in any language. The app starts the program as a separate process and exchanges JSON lines with it over stdin/stdout. If the plugin crashes or hangs, the app keeps working. The signal to exit is the end of stdin; the same happens when the app quits.

The app looks for plugins in:

1. `~/Library/Application Support/pi-gpui/plugins/<plugin>/` (on Linux `~/.config/pi-gpui/plugins/<plugin>/`);
2. `Contents/Resources/plugins/` in the app bundle (on Linux `share/pi-gpui/plugins/` in `pi-gpui.app`), or `plugins/` in the repository when run from a build (built-in plugins; none ship today).

Later, plugins will be installable as pi packages (`pi install`): a plugin folder inside the package, referenced by our key in the package manifest.

### `plugin.json`

```json
{
  "id": "dictation",
  "name": "Dictation",
  "version": "0.1.0",
  "protocol": 1,
  "run": ["./dictation"],
  "contributes": {
    "commands": [
      {
        "id": "dictation.toggle",
        "title": "Dictation",
        "icon": "microphone",
        "keybinding": "cmd-shift-d",
        "placement": ["composer"]
      }
    ]
  }
}
```

- `protocol`: the plugin protocol version (currently `1`). A plugin for another protocol is not loaded. The protocol changes only when messages change incompatibly, not with every app release.
- `run`: the program and its arguments. A path starting with `./` is relative to the plugin folder. Other names are looked up in `PATH` and in the user's login shell, so `["node", "index.js"]` finds Node installed through nvm. A plugin that only declares data (session links, settings, pi extensions) can leave it out.
- `contributes.commands`: commands. The app shows them **before the plugin starts**; the process starts on first use.
  - `id`: must start with the plugin id and a dot.
  - `placement`: where to show a button. `composer` (the message field) is supported today.
  - `icon`: `microphone`, `terminal`, `file`, `sparkle`, `message`, `tool`, `folder`, `refresh`, `check`, `info`, `warning`.
  - `keybinding`: a GPUI keystroke (`cmd-shift-d`). On Linux `cmd` becomes `ctrl`, so one manifest works on both systems.
- `contributes.piExtensions`: pi extension files (relative to the plugin folder) that the app loads into every pi it starts, for example a tool the agent can call.
- `contributes.toolEvents`: pi tool names whose calls the plugin follows. When pi starts one, the app sends `tool.start` (starting the plugin if needed), for example to ask the user something in that call with `prompt.input`.
- `contributes.toolViews`: live views the plugin draws inside tool call rows. `tool` is the pi tool name, `width` and `height` the frame size (the view keeps that aspect ratio), `title` a name for placeholders.
- `contributes.sessionLinks`: where calls of a pi tool name other sessions, so the transcript can open them (see Session links).
- `contributes.settings`: settings shown on the Settings page under the plugin's name (see Settings).
- `activation`: `lazy` (default) starts the plugin on first use; `startup` starts it with the app, for plugins that serve something (a local server, a bridge).
- `permissions`: `"sessions"` lets the plugin list, open and drive pi sessions and follow their events (see Sessions); `"app"` lets it check for updates and restart the app (see App). Without them `sessions.*` and `app.*` requests fail.

### Live views

When pi calls a tool that has a view, the app sends `view.open` and shows the plugin's frames in that tool call. A plugin streams to one call at a time: a newer call of the same tool takes the stream over, and older rows keep their last frame. Frames for other calls are dropped. Clicking a view gives it the keyboard (`view.focus`), keys arrive as `view.key`, and Esc or a click elsewhere gives the keyboard back. Release held keys when focus goes away.

The [DOOM plugin](../examples/plugins/doom) is a complete example: a pi tool `doom`, and a game that runs only while the view has the keyboard.

### Prompts

A plugin can ask the user for text in a field inside a tool call: `prompt.input` with the call's `callId`. The field takes the keyboard; Enter or the submit button answers, Esc or Cancel cancels, and the answer comes back as `prompt.result`. With `secret: true` the text shows as dots, cannot be copied, and has an eye button to reveal it. The answer goes only to the plugin, never to pi or the transcript.

A prompt closes when it is answered, when the plugin sends `prompt.close`, when the plugin exits, or when its tool call ends (then `prompt.result` comes with `cancelled` and `closed`, and nobody waits for an answer).

The [Secrets plugin](../examples/plugins/secrets) is a complete example: a pi tool `request_secret` that waits while the plugin asks for the value in a masked field, stores it in a file and tells the tool only the outcome.

### Forms

`prompt.form` asks several questions in one tool call. The app draws the form, one question at a time, and keeps the answers while the user moves between questions. The plugin gets all of them in one `prompt.result`.

```json
{"method":"prompt.form","params":{
  "id":"call_1","callId":"call_1","title":"Project setup","submitLabel":"Send answers",
  "questions":[
    {"id":"db","title":"Which database?","description":"Used for accounts and billing.",
     "options":[{"label":"Postgres","description":"Relational"},"SQLite"],"allowText":true},
    {"id":"features","title":"Which features?","options":["Auth","Billing","Search"],"multiple":true,"required":false},
    {"id":"notes","title":"Anything else?"}
  ]}}
```

| Question field | Meaning |
|---|---|
| `title` | the question. Required |
| `id` | echoed in the answer. Default: the question's position (`"0"`, `"1"`, ...) |
| `description` | a note under the question |
| `options` | choices: strings or `{ "label", "description?" }`, at most 20. Without options the question is answered with text |
| `multiple` | several options can be picked (checkboxes). Default: one (radio buttons) |
| `allowText` | adds a field for an answer of the user's own. With one choice allowed, typed text replaces the picked option; with `multiple` it comes next to them |
| `required` | the form does not move on until the question has an answer. Default `true` |
| `placeholder` | placeholder of the text field |

A form takes at most 20 questions. With more than one it shows a `2 / 4` counter and Back / Next; the last question has the submit button. Arrows move between the options, Space or a digit picks, Enter goes on, Left and Right change the question, Esc cancels.

The answer has one entry per question, in the order they were asked:

```json
{"method":"prompt.result","params":{"id":"call_1","answers":[
  {"id":"db","selected":[],"labels":[],"text":"MySQL"},
  {"id":"features","selected":[0,2],"labels":["Auth","Search"]},
  {"id":"notes","selected":[],"labels":[]}
]}}
```

`selected` holds the indexes of the picked options, `labels` their labels, `text` what the user typed (absent when empty). When the user cancels, `prompt.result` has `cancelled: true` and `answers` with what was given so far. A form the app cannot show (no questions, a question without a title) is answered at once with `cancelled: true` and an `error` text.

Sending `prompt.form` again with the same `id` and other questions starts the form over. Forms close the same way as text prompts.

The [Ask plugin](../examples/plugins/ask) is a complete example: a pi tool `ask_user_question` that takes several questions and returns the answers to the agent.

### Session links

A tool call can point to other pi sessions, for example the sessions of the subagents it started. The app shows a button for each one under the call, and a click opens that session in a tab. The button works only when the file exists, is a pi session, and its project is in the sidebar. Otherwise it is greyed out with the reason next to it (`file not found`, `not a pi session`, `project … isn't in the sidebar`) and in its tooltip.

A pi extension names the sessions in its tool result:

```ts
return {
  content: [{ type: "text", text: "Reviewer finished" }],
  details: { piGpui: { sessionLinks: [{ file: reviewerSessionFile, label: "Reviewer" }] } },
};
```

`sessionLinks` holds session file paths (absolute, or starting with `~/`) or `{file, label?}` objects. The button shows the label, then the session's title.

For a tool whose code you don't control, a plugin can say where its calls keep session files:

```json
"contributes": {
  "sessionLinks": [
    { "tool": "subagent", "field": "details.results.sessionFile", "label": "Subagent" }
  ]
}
```

`field` starts with `args.` (the call's arguments) or `details.` (its result's `details`) and walks through arrays, so `details.results.sessionFile` takes `sessionFile` from every item of `results`. Both ways work for calls in a running session and in history.

### Plan limits

The app shows how much of a subscription is used, in the bar at the bottom and in the context popover. It knows this only for providers that say so in the headers of their answers. A pi extension can report it for the others:

```ts
ctx.ui.setStatus("pi-gpui:limits", JSON.stringify({
  provider: ctx.model.provider,
  limits: [
    { windowMinutes: 300, usedPercent: 12, resetsAt: 1798300800000 },
    { windowMinutes: 0, usedPercent: 40, label: "Credits" },
  ],
}));
```

`windowMinutes` is the length of the window (300 is shown as "5h", 10080 as "Weekly"), `usedPercent` goes from 0 to 100, `resetsAt` is optional and in Unix milliseconds. `label` replaces the name made from the window; give one when there is no window and `windowMinutes` is 0. The limits are shown while a model of `provider` is selected, in place of the ones from the headers. Each report replaces the one before; an empty `limits` goes back to the headers.

The [Usage limits plugin](../examples/plugins/usage-limits) is a complete example. It asks the providers with the login pi has, which the app itself never does.

### Sections in the context popover

The popover that opens from the ring next to the model shows the context, the prompt cache, plan limits and the session's totals. A pi extension can add a section of its own:

```ts
ctx.ui.setStatus("pi-gpui:section:my-plugin", JSON.stringify({
  title: "Claude",
  rows: [
    { label: "Extra usage", value: "$12.40 of $50.00" },
    { label: "Opus, weekly", value: "38%" },
  ],
}));
```

After `pi-gpui:section:` comes a name of your own, so sections of several plugins stand next to each other, sorted by that name. `value` is text or a number and can be left out. The first 12 rows are shown. Each report replaces the one before; `ctx.ui.setStatus("pi-gpui:section:my-plugin", undefined)` takes the section away. It belongs to the session whose pi reported it, and it is gone when pi restarts until the extension reports again (`session_start` is a good moment).

In a terminal pi shows such a status as text, so report only when `ctx.mode === "rpc"`. The [Usage limits plugin](../examples/plugins/usage-limits) does this for Claude, ChatGPT and OpenRouter.

### Settings

A plugin declares its settings in the manifest; the Settings page shows them in a group named after the plugin, and settings.json stores them as top-level `"<plugin id>.<key>"` values (`"remote-mcp.port": 7319`), so they can be edited by hand like any other setting.

```json
"contributes": {
  "settings": [
    { "key": "port", "title": "Port", "description": "Where the server listens.", "type": "number", "default": 7319, "min": 1, "max": 65535 },
    { "key": "token", "title": "Token", "type": "string", "secret": true, "placeholder": "Paste a token" },
    { "key": "online", "title": "Reachable from the internet", "type": "boolean", "default": false },
    { "key": "mode", "title": "Mode", "type": "select", "options": ["fast", { "value": "safe", "label": "Safe" }], "default": "safe" }
  ]
}
```

- `type`: `string` (a text field; `secret` hides the text), `number` (`min`, `max`), `boolean` (a switch) or `select` (one of `options`: values, or `{value, label}`).
- `default` must fit the type; without it: `""`, `false`, `min` or 0, the first option.
- A stored value that does not fit (wrong type, out of range) counts as the default.

The plugin gets its values as `settings` in `initialize` and again as `settings.changed` whenever one of them changes (from the page, the file or `settings.set`). Values are `{key: value}` with the plugin's own keys, defaults included.

## Protocol 1

Every message is a JSON object on a single line; lines end with `\n`. A message looks like `{"method": "...", "params": {...}}`. Most messages are notifications without a reply.

A plugin message with an `id` is a request: the app always answers it with `{"id": ..., "result": {...}}` or `{"id": ..., "error": {"message": "..."}}`, also for unknown methods. Requests may be answered out of order.

### App → plugin

| Method | Params | When |
|---|---|---|
| `initialize` | `protocol`, `app`, `plugin.id`, `plugin.dir`, `settings` | right after start |
| `settings.changed` | `settings` | a value of the plugin's settings changed |
| `command.run` | `command`, `workspace?`, `session?` | the user pressed a button or keybinding |
| `view.open` | `tool`, `callId`, `args`, `workspace?`, `session?` | pi called a tool this plugin draws; stream to `callId` from now on |
| `view.focus` | `callId`, `focused` | the view got or lost the keyboard |
| `tool.start` | `tool`, `callId`, `args`, `workspace?`, `session?` | pi started a call of a tool in `contributes.toolEvents` |
| `prompt.result` | `id`, `value` or `answers` or `cancelled`, `closed?` | the user answered or cancelled a prompt: `value` for `prompt.input`, `answers` for `prompt.form` (see Forms). `closed` means its tool call ended first |
| `view.key` | `callId`, `key`, `down` | a key went down or up in a focused view. `key` is GPUI's name (`up`, `space`, `a`; the typed character on non-Latin layouts); modifiers come as `control`, `shift`, `alt` |

### Plugin → app

| Method | Params | Effect |
|---|---|---|
| `composer.insert` | `text`, `replaceLast?`, `spaceBefore?` | inserts text at the cursor of the active message field. `replaceLast` replaces the plugin's previous insertion (for partial results). `spaceBefore` adds a space when the character before the insertion is not whitespace |
| `composer.setText` | `text` | replaces the whole message field |
| `command.setState` | `command`, `active` | toggled state of the button (for example, recording) |
| `status.set` | `id`, `text`, `tone?`, `busy?` | a status item in the title bar; `busy` shows a spinner; `tone`: `info`, `warning`, `error`, `success` |
| `status.clear` | `id` | removes a status item |
| `notify` | `message`, `tone?` | a notice in the window |
| `view.frame` | `callId`, `data`, `mimeType` | a frame for a live view: base64 `image/jpeg` or `image/png`. Ignored unless `callId` is the call the plugin streams to |
| `prompt.input` | `id`, `callId`, `title`, `description?`, `placeholder?`, `submitLabel?`, `secret?` | a text field in that tool call (see Prompts). The same `id` again updates the open prompt |
| `prompt.form` | `id`, `callId`, `questions`, `title?`, `submitLabel?` | a form of questions in that tool call (see Forms) |
| `prompt.close` | `id` | removes an open prompt without an answer |
| `log` | `message` | a line in the app log (stderr) |

The app ignores unknown methods, so the protocol can grow without breaking older plugins.

### Settings requests

Any plugin, for its own settings:

| Method | Params | Result |
|---|---|---|
| `settings.get` | | `settings`: the current values |
| `settings.set` | `key`, `value` | `{}`; writes `"<plugin id>.<key>"` to settings.json. Fails for undeclared keys and values that do not fit |

### Sessions

With `"permissions": ["sessions"]` a plugin can drive pi sessions the way the user does: what it sends shows in the transcript, and the user sees the same session. An open session has a short id (`"1"`, `"2"`, …) that stays valid until the app quits.

Requests:

| Method | Params | Result |
|---|---|---|
| `sessions.list` | `limit?` (recent sessions per project, default 20) | `projects`: `[{path, name, sessions: [{file, title, modified, hidden, open}]}]` (`modified` in Unix ms, `open` the id when open); `open`: session summaries |
| `sessions.open` | `workspace`, `file?`, `focus?` | the summary. Opens the session file, or a new session when `file` is absent; adds the project to the sidebar if needed. `focus` also shows it in the window |
| `sessions.get` | `session` | the summary |
| `sessions.focus` | `session` | the summary; the session is shown in the window |
| `sessions.prompt` | `session`, `message`, `mode?` | pi's `prompt` response data (`disposition`). While pi works the message steers; `mode: "followUp"` queues it until the run ends |
| `sessions.abort` | `session` | stops the run, like Esc |
| `sessions.answer` | `session`, `question`, `answer?` / `confirmed?` / `cancel?` | answers the extension question pi waits on. `answer` is an option (or its 1-based number) or text |
| `sessions.rpc` | `session`, `command` | pi's response data for a pi RPC command. Allowed: reads (`get_state`, `get_messages`, `get_session_stats`, `get_commands`, `get_available_models`, `get_tree`, …) and settings (`set_model`, `set_thinking_level`, `set_session_name`, `compact`, `bash`, `clear_queue`, …). Prompts, forks and session switches are not |
| `sessions.rename` | `session` or `file`, `name`, `workspace?` | `{}`. Renames an open session (by id or file) through its pi, or a closed session file without opening it, like renaming in the sidebar. `workspace` is the session's project when the app cannot tell |
| `sessions.reload` | `session`, `force?` | the summary. Restarts pi for the session (like ⌘⇧R for one session) so it picks up updated pi, extensions and settings; the transcript is read again. Fails while pi works unless `force` |
| `sessions.subscribe` | `session` (an id or `"*"`) | starts the events below |
| `sessions.unsubscribe` | `session` | stops them |

A session summary is `{id, workspace, file, title, status, running, compacting, model, thinkingLevel, question, active}`. `status` is `ready`, `busy` or `stopped`; `question` is the extension question pi waits on (`{id, kind, title, message, options}`) or `null`; `active` means it is shown in the window.

Events for subscribed sessions (app → plugin):

| Method | Params | When |
|---|---|---|
| `session.events` | `session`, `events` | pi's own records of that session, in order: the [JSON event stream](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/json.md) (`agent_start`, `message_update`, `tool_execution_end`, `agent_settled`, …) and `extension_ui_request`. Responses to commands are not included. `{"type": "process_exited"}` when pi stops |
| `session.state` | `session` (a summary) | a session opened, or its title, file or running state changed |
| `session.closed` | `session` (the id) | the session was closed (its project removed) |

The [Git Status plugin](../examples/plugins/git-status) is a small example: it follows `session.state` and shows the git branch of the active project as a status item.

### App

With `"permissions": ["app"]`:

| Method | Params | Result |
|---|---|---|
| `app.checkUpdates` | | `app`: `{version, status, available?, error?}` (`status` is `upToDate`, `available`, `ready` or `failed`; `ready` means `available` is downloaded, `available` that it waits for the user to download it, because `auto_update` in settings.json is `ask` or `off`); `pi`: `{version, available?}` and `packages`: `[{source, name, current, available}]` when pi is installed. Shows the result in the window like "Check for Updates…". A found release downloads before the answer, unless it waits for the user |
| `app.restart` | `force?` | `{restarting, update}`. Answers, then quits and starts the app again, installing a downloaded update (`update` is its version or `null`). Fails while pi works unless `force`. Plugins and session ids start over |

### JavaScript example

```js
import readline from "node:readline";

const send = (method, params = {}) =>
  process.stdout.write(JSON.stringify({ method, params }) + "\n");

readline.createInterface({ input: process.stdin }).on("line", (line) => {
  const { method, params } = JSON.parse(line);
  if (method === "command.run" && params.command === "hello.insert") {
    send("composer.insert", { text: "Hello from a plugin", spaceBefore: true });
  }
});
```

`readline` is fine for protocol 1: the app never writes the U+2028/U+2029 characters inside lines (it escapes them).

## Performance

A plugin runs next to the user's work all day, so it should cost nothing while idle.

- Wait on events, never poll: stdin lines, file watches (`fs.watch`, FSEvents), sockets. A short timer is acceptable only as a fallback when an event can be missed.
- Start fast and do heavy setup lazily, on the first command or view that needs it.
- Send only what changed: one `status.set` per state change, not per tick. Frames only while a view is live and focused, at the rate the content changes.
- Keep messages small. Encode frames at the size the view shows (JPEG for video, PNG for flat UI).
- Cache what you read and invalidate it on change events, not on every call.
- Exit when stdin closes and release everything you opened.

## Permissions

macOS asks for permissions on behalf of the app that started the process. While Pi GPUI runs from a terminal, the permission prompt names the terminal; for a bundled `.app` it names the app.

## Security

A plugin runs with the user's permissions, like a pi extension. Install plugins only from sources you trust. A plugin cannot run code inside the app or break its interface: it can only send the messages described above.

## Planned

- A binary channel for view frames, for larger views at full frame rate.
- Panels and tabs described as data built from our components.
- Highlighting grammars and themes as data.
- Installing plugins as pi packages and a plugin list in settings.
