# Usage limits plugin

Shows how much of your plan is used, in the bar at the bottom of the window
and in the context popover: for example `5h 12%` and `Weekly 40%`.

Click the ring next to the model for the popover. There the plugin also adds a
section with what is not a limit:

- Claude: Opus and Sonnet by themselves when the plan counts them, and extra
  usage (`$12.40 of $50.00`);
- ChatGPT: the plan and the credits left;
- OpenRouter: spent today and this month, and what is left on the key.

The app shows the limits of ChatGPT and Claude plans without this plugin, but
only after an answer, because it reads them from the headers of the answer.
This plugin asks the provider, so the numbers are there when a session opens,
and it knows more providers: Kimi Code, Claude and ChatGPT plans, Z.ai,
MiniMax, and OpenRouter keys that have a limit.

**It uses your login.** To ask, it sends the login or API key pi has for the
provider of the current model to that same provider. It sends nothing anywhere
else and stores nothing. Most of the addresses are not documented by the
providers, so they can stop working, and a provider may not like being asked
this way. The addresses are at `PROVIDERS` in `pi-extension.ts`.
If you reach a provider through a proxy, the plugin does not ask at all.

It asks when a session starts, when the model changes and when pi has
finished, at most once a minute.

Install: copy this folder to
`~/Library/Application Support/pi-gpui/plugins/usage-limits`
(`~/.config/pi-gpui/plugins/usage-limits` on Linux) and reload the sessions.

For a project on another machine, copy `pi-extension.ts` to
`~/.pi/agent/extensions/usage-limits.ts` there: the app does not copy
extensions to other machines.

To show limits of another provider, write a pi extension that reports them the
same way: see "Plan limits" and "Sections in the context popover" in
[docs/PLUGINS.md](../../../docs/PLUGINS.md).

By [danlinyu](https://github.com/danlinyu).
