# Pi GPUI in English. This is the source catalog: every other language is a
# file like this one with the same ids, and a text that a language does not
# have is shown from here.
#
# The format is Fluent (https://projectfluent.org/fluent/guide/).
#   id = Text with a { $name } that the app fills in.
# A text that depends on a number picks a form by it:
#   sessions = { $count ->
#       [one] { $count } session
#      *[other] { $count } sessions
#   }
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.
#
# Not here, and always in English: what pi, the model and plugins write, and
# the errors a plugin gets back from the app.

# The name of this language, in the language itself.
language-name = English

## The menu bar

menu-about = About Pi GPUI
menu-check-for-updates = Check for Updates…
menu-settings = Settings…
menu-services = Services
menu-hide = Hide Pi GPUI
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit Pi GPUI
menu-file = File
menu-new-session = New Session
menu-close-session = Close Session
menu-reload-sessions = Reload Project Sessions
menu-reload-all-sessions = Reload All Sessions
menu-add-project = Add Project…
menu-search-sessions = Search Sessions…
menu-edit = Edit
menu-undo = Undo
menu-redo = Redo
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
menu-select-all = Select All
menu-find = Find…
menu-find-next = Find Next
menu-find-previous = Find Previous
menu-view = View
menu-left-panel = Left Panel
menu-right-panel = Right Panel
menu-files = Files
menu-changes = Changes
menu-session-tree = Session Tree
menu-change-model = Change Model
menu-toggle-details = Expand or Collapse Step Details
menu-bigger-text = Bigger Text
menu-smaller-text = Smaller Text
menu-default-text-size = Default Text Size
menu-enter-full-screen = Enter Full Screen
menu-window = Window
menu-minimize = Minimize
menu-zoom = Zoom

## The title bar

titlebar-working = Working
titlebar-ready = Ready
titlebar-stopped = Stopped
titlebar-settings = Settings
titlebar-search = Search
titlebar-session-tree = Session tree
titlebar-collapse-step-details = Collapse step details
titlebar-expand-step-details = Expand step details
titlebar-settings-and-more = Settings and more
titlebar-left-panel = Left panel
titlebar-right-panel = Right panel
titlebar-downloading = Downloading { $version }
titlebar-restart-to-update = Restart to update
titlebar-downloaded = Pi GPUI { $version } is downloaded
titlebar-dismiss = Dismiss
titlebar-minimize = Minimize
titlebar-restore = Restore
titlebar-maximize = Maximize
titlebar-close = Close

## The side panels

panel-projects = Projects
panel-files = Files
panel-changes = Changes

## Tabs and the sidebar

hub-empty-no-projects = Add a project folder to get started
hub-empty-no-session = Pick a session on the left or start a new one
hub-add-project = Add project
hub-new-session = New session
hub-close-question = Close "{ $title }"?
hub-close-about = pi is still working in this session. Closing it stops the run. The session itself is kept.
hub-close = Close
hub-stop-pi = Stop pi
hub-stop-question = Stop pi in "{ $title }"?
hub-stop = Stop
hub-cancel = Cancel
hub-projects-not-saved = Could not save the project list: { $error }
hub-close-all-sessions = Close all sessions
hub-settings = Settings
hub-close-settings = Close settings
hub-close-session = Close session
hub-close-file = Close file
hub-search-sessions = Search sessions
# The menu of a side panel.
hub-move-to-the-left = Move to the left
hub-move-to-the-right = Move to the right
hub-hide-panel = Hide panel
hub-check-for-updates = Check for Updates
hub-about = About Pi GPUI
hub-quit = Quit
hub-reload-project = Reload the sessions of this project
hub-remove-while-running = Work is running: stop it first
hub-remove-project = Remove from list
hub-hide-hidden-sessions = Hide hidden sessions
hub-no-sessions-yet = No sessions yet
hub-loading-sessions = Loading sessions…
# The "…" button on a session of the sidebar.
hub-more = More
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Show
hub-hide-toggle = Hide
hub-move-to-trash = Move to Trash
hub-rename = Rename
hub-show-session = Show session
hub-hide-session = Hide session
hub-delete-menu = Delete…
hub-session-name = Session name
hub-pi-not-ready = pi is not ready yet; try again in a moment.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = This session is open in { $holder }. Rename it there or close it first.
hub-could-not-rename = Could not rename the session: { $error }
hub-close-all-about = Closing stops the runs. The sessions themselves are kept.
hub-close-all = Close All
hub-delete-question = Delete "{ $title }"?
hub-delete-about = The session file moves to the Trash, so it can still be restored from there.
hub-delete-confirm = Delete
hub-delete-open-elsewhere = This session is open in { $holder }. Close it there first.
hub-could-not-delete = Could not delete the session: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } hidden session
   *[other] { $count } hidden sessions
}
hub-close-all-question = { $count ->
    [one] pi is working in a session. Close all anyway?
   *[other] pi is working in { $count } sessions. Close all anyway?
}

## Notices and questions of the window

hub-up-to-date = Pi GPUI { $version } is up to date.
hub-update-ready = Pi GPUI { $version } is ready: use "Restart to update" in the title bar.
hub-update-available = Pi GPUI { $version } is available: click it at the bottom of the left panel to see the changes and download it.
hub-update-failed = Update failed: { $error }
hub-updated = Updated to Pi GPUI { $version } (from { $previous }).
hub-restart-question = pi is still working. Restart anyway?
hub-restart-about = Running work stops; the sessions themselves are saved.
hub-restart = Restart
hub-reload = Reload
hub-plugin-needs-session = Open a session first: the plugin has nowhere to insert text.
# A pi-gpui:// link that points to a folder that is gone.
hub-link-no-project = Cannot open { $url }: no such project folder.
# The button of the folder picker.
hub-add = Add
hub-picker-failed = Could not open the folder picker: { $error }
hub-project-still-running = Work is still running in "{ $project }". Stop it before removing the project.
hub-add-a-project-first = Add a project first.
hub-another-app = another app
hub-open-elsewhere = This session is open in { $holder }. Close it there first: pi does not protect a session file from two writers.
hub-pi-being-checked = pi is still being checked, try again in a moment.
hub-pi-not-ready-steps = pi is not ready: see the steps in the main area.
hub-reload-question = { $count ->
    [one] pi is working in a session. Reload anyway?
   *[other] pi is working in { $count } sessions. Reload anyway?
}
hub-reloaded = { $count ->
    [one] Reloaded { $count } session.
   *[other] Reloaded { $count } sessions.
}

## When pi is missing, too old or too new

setup-checking-pi = Checking pi…
# The chip at the bottom of the sidebar.
setup-chip-not-installed = pi not installed
setup-chip-did-not-start = pi did not start
setup-chip-update-needed = pi { $version } · update needed
setup-chip-not-supported = pi { $version } · not supported yet
setup-install-title = Install pi to get started
setup-install-about = Pi GPUI is a window for the pi coding agent. Install pi once; your models, extensions and sessions are shared with the terminal.
setup-update-title = Update pi
setup-update-about = pi { $version } is installed. This app needs pi { $needed } or newer.
setup-newer-title = pi { $major }.{ $minor } is newer than this app
setup-newer-about = This version of Pi GPUI supports pi { $major }.x. A newer app version may support pi { $installed }.
setup-failed-title = Could not start pi
setup-failed-about = pi was found, but `pi --version` did not answer.
setup-copy = Copy
setup-check-again = Check again
setup-checks-on-return = Also checks again when you return to the app
# Above a command to copy.
setup-installer = Installer
setup-npm = Or with npm (Node.js 22.19+)
setup-pi-documentation = pi documentation
setup-unusual-place = Installed somewhere unusual? Set PI_EXECUTABLE to its path and reopen the app.
setup-run-in-a-terminal = Run in a terminal
setup-update-with-npm = Installed with npm? Run the npm install command again instead.
setup-found = Found { $program }
setup-check-for-updates = Check for Updates
setup-check-pi-again = Check pi again
setup-found-version = Found pi { $version } at { $program }
setup-error = Error
setup-needs-node = pi needs Node.js 22.19 or newer on the same PATH.

## Chat

chat-message-placeholder = Message pi…
# The name of a pasted picture in the message field.
attachment-image = Image { $number }
chat-link-checking = Checking { $session }
chat-link-open = Open { $session }
chat-link-project-missing = project { $project } isn't in the sidebar
chat-link-add-project = This session belongs to { $folder }. Add that project to the sidebar to open it here.
chat-link-current = This is the session you're in
chat-new-session = New session
chat-could-not-start = Could not start { $program }: { $error }
chat-pi-is-not-connected = pi is not connected
chat-unrecognized-line-from-pi = Unrecognized line from pi: { $line }
chat-run-stopped = Run stopped.
chat-retry = Retry { $attempt }/{ $attempts }: { $error }
chat-retries-did-not-help = Retries did not help
chat-compaction-failed = Compaction failed
chat-extension-error = Extension error in { $extension }: { $error }
chat-unknown-error = unknown error
chat-go-back-not-in-tree = Could not go there: this message is not in pi's session tree.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Session: { $file }
    Messages: { $from_you } from you, { $answers } answers, { $tool_calls } tool calls.
    Tokens: { $input } in, { $output } out, { $cache_read } cache read.
    Cost: ${ $cost }.
    { $context }
chat-info-not-saved = not saved yet
chat-info-context = Context: { $tokens } of { $window } ({ $percent }%).
chat-info-context-unknown = Context: unknown until the next answer.
chat-copied-the-last-answer = Copied the last answer.
chat-nothing-to-copy = There is no answer to copy yet.
chat-exported-to = Exported to { $path }
chat-wait-to-clone = Wait until pi is idle, then clone.
chat-name-usage = Usage: /name <new session name>
chat-wait-to-compact = Wait until pi finishes, then compact.
chat-wait-to-move = Wait until pi is idle, then move in the tree.
chat-move-needs-extension = Moving in the tree needs the app's pi extension, which could not be written to the app data folder.
chat-fork-not-a-point = Could not fork: pi does not list this message as a fork point.
chat-fork-cancelled = An extension cancelled the fork.
chat-search-models = Search models…
chat-unknown-status = unknown status
chat-pi-exited = pi exited ({ $status }).
chat-status-forking = Forking…
chat-status-moving = Moving in the session tree…
chat-status-compacting = Compacting context…
chat-status-loading = Loading history…
chat-status-sending = Sending…
chat-status-waiting = Waiting for your answer…
chat-status-running = Running { $tool }…
chat-status-writing = Writing…
chat-status-thinking = Thinking…
chat-status-working = Working…
chat-model = Model
chat-restart-pi = Restart pi
chat-steering-message = Steering message
chat-live-log = Live log
chat-full-log = Full log
chat-summary-branch = Summary of the branch you left
chat-summary-compacted = Context compacted
chat-summary-stopped = Compaction stopped
chat-summary-failed = Compaction failed: { $reason }
chat-summary-tokens = { $before } → { $after } tokens
chat-summary-from-tokens = from { $before } tokens
chat-fork-from-this-message = Fork from this message
chat-fork-after-this-turn = Fork after this turn
chat-go-back-to-message = Go back and edit this message
chat-go-back-to-this-answer = Go back to this answer
chat-loading-models = Loading models…
chat-no-models-match = No models match
chat-thinking-level = Thinking
chat-change-model = Change model
chat-to-stop = to stop
# Next to the keys, like "to stop": the message waits until pi is done.
chat-to-queue = to queue
chat-steer-the-run = Steer the run
chat-queued-header = Queued ({ $count })
# After a run was stopped or failed: nothing is sent by itself until then.
chat-queue-held = Queued ({ $count }), sent after your next message
chat-queue-steer-now = Steer now
chat-queue-send-now = Send now
chat-queue-edit = Edit queued message
chat-queue-remove = Remove from queue
chat-send = Send
chat-bash-already-running = A shell command is already running. Press Esc to stop it first.
chat-bash-cancelled = Command cancelled.
chat-bash-exit-code = Exited with code { $code }
chat-run-shell-command = Run shell command
chat-shell-input = Shell command, pi sees the output
chat-shell-input-private = Shell command, hidden from pi
chat-stop = Stop
chat-compact-context = Compact context
chat-attach-files = Attach files or folders
chat-attach-prompt = Attach
chat-loading-session-history = Loading session history…
chat-ready = Ready
# $key is the key that sends, like "Enter" or "⌘↩".
chat-empty-hint = Describe a task below. { $key } sends it to pi.
chat-provider-error = Provider error
chat-response-interrupted = Response interrupted.
chat-hide-output = Hide output
chat-show-output = Show output
chat-hide-details = Hide details
chat-show-details = Show details
chat-show-in-full = Show in full
chat-hide-summary = Hide summary
chat-show-summary = Show summary
chat-hide-thought = Hide thought
chat-show-thought = Show thought
chat-open-file = Open file
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … { $count } more line
   *[other] … { $count } more lines
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } earlier line
   *[other] … { $count } earlier lines
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $tokens } tokens in { $seconds } s
chat-copy-code = Copy Code
chat-copy-as-markdown = Copy as Markdown
chat-copy-message = Copy message
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = provider error

## Chat: the command menu, the session tree and the context ring

chat-select = Select
chat-complete = Complete
chat-run = Run
chat-add-the-skill = Add the skill
chat-add-the-file = Add the file
chat-loading-files = Loading files…
chat-close = Close
chat-loading-the-session-tree = Loading the session tree…
chat-tree-empty = Nothing here yet: send a message first.
chat-your-message = Your message
chat-answer = Answer
chat-compaction-summary = Compaction summary
chat-branch-summary = Branch summary
chat-session-tree = Session tree
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } entry
   *[other] { $entries } entries
}, { $branches ->
    [0] no branches
    [one] { $branches } branch point
   *[other] { $branches } branch points
}
chat-move = Move
chat-branches = Branches
chat-go-here = Go here
chat-go-here-summarize = Go here, summarize the branch you leave
chat-fork-into-a-new-session = Fork into a new session
chat-context-compacted = Context compacted
chat-branch-summary-of = Branch summary: { $text }
# Who wrote an entry of the tree.
chat-tree-you = You
# A mark on the entry of the tree the session is at.
chat-tree-current = current
chat-context-used = Context { $percent }% used
chat-context-usage = Context usage
chat-context-used-of = { $percent }% used · { $tokens } / { $window } tokens
chat-context-known-later = Known after the next answer · { $window } tokens
chat-unknown-for-this-model = Unknown for this model
chat-compacts-automatically-at = Compacts automatically at { $percent }%
chat-automatic-compaction-is-off = Automatic compaction is off
chat-context-window = Context window
chat-last-turn = Last turn
chat-cache-share = { $percent }% cached
chat-expires-in = Expires in
# Instead of the time left, in "Expires in".
chat-cache-expired = expired
chat-prompt-cache = Prompt cache
chat-plan-limits = Plan limits
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = resets in { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }% of { $limit }
chat-last-answer = Last answer
chat-speed = Speed
chat-written = Written
chat-this-session = This session
chat-input-output = Input / Output
chat-cache-read-write = Cache read / write
chat-cost = Cost
chat-subscription = Subscription

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = app
slash-source-extension = extension
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instructions]
slash-arguments-provider = [provider]
slash-arguments-name = <name>
slash-compact = Summarize earlier history to free up context
slash-tree = Browse the session tree and move to another point
slash-fork = Fork a new session from one of your messages (opens the tree)
slash-clone = Copy this session into a new one
slash-model = Switch the model
slash-login = Log pi in to a model provider
slash-logout = Log pi out of a model provider
slash-new = Start a new session
slash-name = Rename this session
slash-session = Show session info, usage and cost
slash-copy = Copy the last answer
slash-export = Export the session to HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Type your answer. Enter sends it, Esc cancels.
dialog-yes = Yes
dialog-no = No
dialog-answer-below = Answer in the message field below
dialog-empty-answer = (empty answer)
dialog-cancelled = Cancelled
dialog-closed = No longer waiting for an answer
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = choose
dialog-key-answer = answer
dialog-key-send = send
dialog-key-cancel = cancel
dialog-or-type = or type the number or your own answer below
dialog-pi-is-asking = pi is asking
dialog-pi-asked = pi asked

## Chat: the full output of a command

log-lines = { $count ->
    [one] { $count } line
   *[other] { $count } lines
}
log-loading = Loading the full log…
log-file-gone = The full log is gone ({ $error }); this is what pi reported.
log-showing-the-end = Showing the last 16 MB; { $megabytes } MB more are in the log file.
log-live = Live: the newest output (pi sends up to 2,000 lines or 50 KB). The full log opens here when the command ends.
log-cut-and-gone = pi cut this output, and its full log file is gone.
log-no-output-yet = No output yet…
log-no-output = No output.
log-copy-the-log = Copy the log
log-call = Call
log-output = Output
log-copy-the-call = Copy the call
log-open-in-editor = Open in editor
log-close = Close

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = file not found
link-file-not-found-long = { $file } doesn't exist.
link-unreadable = can't be read
link-unreadable-long = { $file } can't be read: { $error }.
link-not-a-session = not a pi session
link-not-a-session-long = { $file } isn't a pi session file.

## Plugins

plugin-show = Show
plugin-hide = Hide
plugin-cancel = Cancel
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = submit
plugin-key-next = next
plugin-key-cancel = cancel
plugin-key-move = move
plugin-key-toggle = toggle
plugin-key-pick = pick
# Under a field for a secret such as an API key.
plugin-secret-note = Goes to the plugin, not to the model or the chat
plugin-next = Next
plugin-back = Back
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Playing in a newer message
plugin-release-keyboard = Esc to release the keyboard
plugin-click-to-play = Click to play
plugin-starting = Starting { $title }…
plugin-type-your-answer = Type your answer
plugin-other = Other
plugin-already-loaded = Plugin { $id } is already loaded; skipped the copy in { $folder }.
plugin-not-loaded = Plugins not loaded: { $errors }
plugin-input = Input
plugin-secret-placeholder = Paste or type the value
plugin-submit = Submit
plugin-unavailable = Plugin "{ $name }" is unavailable: { $error }
plugin-no-messages = Plugin "{ $name }" does not accept messages: { $error }
plugin-could-not-start = Could not start plugin "{ $name }": { $error }
plugin-stopped = Plugin "{ $name }" stopped with an error. { $details }

## Search in sessions

search-placeholder = Search sessions…
search-match-case = Match case
search-match-whole-words = Match whole words
search-use-regular-expression = Use regular expression
search-invalid-regular-expression = Invalid regular expression: { $error }
search-about = Searches what you wrote and what pi answered, in the sessions of every project in the sidebar. Tool output isn't searched.
search-no-matches = No matches
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } match
   *[other] { $shown } matches
} in { $sessions ->
    [one] { $sessions } session
   *[other] { $sessions } sessions
}
# { $found } is the text above.
search-found-truncated = { $found }. Stopped at { $limit }: narrow the search to see the rest
search-matches = { $matches ->
    [one] { $shown } match
   *[other] { $shown } matches
}
search-searching = Searching
search-more-lines = More lines match in this session; open it to see them.
# The title of the search.
search-title = Search sessions
search-close-search = Close search
search-regex-too-big = the regular expression is too big
search-untitled-session = Untitled session

## Find in the session (⌘F): a bar over the messages

find-placeholder = Find in this session…
find-no-matches = No matches
find-previous = Previous match
find-next = Next match
find-close = Close

## The Changes panel

changes-modified = Modified
changes-added = Added
changes-deleted = Deleted
changes-renamed = Renamed
changes-untracked = Untracked
changes-renamed-from = Renamed from { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
changes-more-lines = { $count ->
    [one] { $count } more line not shown
   *[other] { $count } more lines not shown
}
changes-binary-file = Binary file
changes-no-text-changes = No text changes
changes-no-session = Open a session to see its project's changes.
changes-reading-git-diff = Reading git diff…
changes-not-a-repository = This project is not a git repository.
changes-git-diff-failed = git diff failed: { $error }
changes-none = No changes against HEAD.
changes-title = Working tree against HEAD
changes-refresh = Refresh
changes-unified = Unified
changes-split = Split
changes-split-needs-room = Two columns need a wider panel
changes-could-not-run-git = could not run git: { $error }
changes-git-exited-with = git exited with { $status }
changes-review-add-comment = Add review comment on this line
changes-review-clear = Clear all review comments
changes-review-comment-placeholder = Write a review comment for the agent…
changes-review-count =
    { $count ->
        [one] 1 review comment
       *[other] { $count } review comments
    }
changes-review-delete = Delete comment
changes-review-edit = Edit comment
changes-review-save = Save
changes-review-send = Send to agent

## The Files panel

files-reveal-in-finder = Reveal in Finder
files-show-in-file-manager = Show in File Manager
files-no-session = Open a session to see its project's files.
files-could-not-read = Could not read the folder: { $error }
files-empty = This folder is empty.
files-refresh = Refresh
files-open-in-editor = Open in editor
files-add-to-message = Add to message
files-copy-relative-path = Copy relative path

## The file viewer

file-loading = Loading…
file-empty = This file is empty.
file-binary = Binary file, not shown here.
file-too-large = This file is larger than { $megabytes } MB and too big to show here.
file-read-failed = Could not read the file: { $error }
file-image-failed = Could not show the image: { $error }
file-image-too-large = This image is too large to show here.
file-preview = Preview
file-source = Source
file-wrap = Wrap
file-wrap-hint-on = Long lines wrap
file-wrap-hint-off = Long lines scroll sideways
file-edit = Edit
file-edit-hint = Edit this file
file-edit-too-large = Files over 100 KB cannot be edited here
file-edit-not-utf8 = Only UTF-8 text can be edited here
file-edit-done = Done
file-save = Save
file-save-hint = Save the file
file-save-failed = Could not save: { $error }
file-unsaved = Unsaved edits
file-disk-changed = The file changed on disk since you started editing it.
file-disk-gone = The file was deleted on disk. Your text is still here.
file-disk-load = Load the File
file-disk-overwrite = Overwrite
file-close-dirty-question = Save the changes to { $name }?
file-close-dirty-about = They will be lost if you don't save them.
file-close-discard = Don't Save
file-changes-count = ±{ $count }
file-changes-count-hint = Jump to the next change since HEAD
file-find-placeholder = Find in this file…
file-find-count = { $current } of { $total }
file-find-count-more = { $current } of { $total }+
# { $count } is a number that picks the form; { $shown } is { $count }
# written for reading: "1,204".
file-status-lines = { $count ->
    [one] { $shown } line
   *[other] { $shown } lines
}
file-status-chars = { $count ->
    [one] { $shown } character
   *[other] { $shown } characters
}
file-status-eol-mixed = mixed line endings
# The size of the file in the footer of a file tab. { $size } is the number
# in that unit: "512", "1.5".
file-status-bytes = { $size } B
file-status-kilobytes = { $size } KB
file-status-megabytes = { $size } MB
file-status-gigabytes = { $size } GB

## Settings

settings-no-such-theme = No theme "{ $name }" in the themes folder; following the system appearance.
settings-could-not-save = could not save: { $error }
settings-not-an-object = the file must contain one JSON object
settings-theme-file-empty = "themes" has no themes
settings-theme-needs-background = needs a "background" color (or "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = "{ $text }" does not fit { $setting }.
settings-theme-not-loaded = Theme not loaded: { $error }
settings-width-standard = Standard
settings-width-wide = Wide
settings-width-full = Full
settings-new-theme = New theme
settings-could-not-create-a-theme = Could not create a theme: { $error }
settings-open-the-themes-folder = Open the themes folder
# The buttons around a text size.
settings-smaller = Smaller
settings-larger = Larger
settings-title = Settings
settings-about = Saved in { $file }. The file is the source of truth: edit it by hand or let an agent change it, and the app applies it on save.
settings-open-settings-json = Open settings.json
settings-file-unreadable = settings.json could not be read, the previous settings stay in effect: { $error }
settings-model-providers = Model providers
settings-language = Language
settings-language-about = The language of the interface. System follows the languages of your device. What pi and the model write stays as it is.
# The first choice of the language: follow the system.
settings-language-system = System
settings-your-languages = Your languages
settings-your-languages-about = Fluent files in { $folder }. A file named after a new language, such as de.ftl, adds it; one named after a language above changes its texts. Edits apply on save.
settings-new-language = New language
settings-could-not-create-a-language = Could not create a language file: { $error }
settings-open-the-languages-folder = Open the languages folder
settings-appearance = Appearance
settings-theme-palette = Theme palette
settings-theme-palette-about = Built-in colors for the interface and code.
settings-theme-mode = Theme mode
settings-mode-system = System
settings-mode-light = Light
settings-mode-dark = Dark
settings-theme-mode-about = System follows your device’s light or dark appearance.
settings-your-themes = Your themes
settings-your-themes-about = JSON files in { $folder }. Six colors are enough; Zed themes work too. Edits apply on save.
settings-chat-width = Chat width
settings-chat-width-about = Messages and the message field are at most { $width } px wide. Another width can be set in settings.json.
settings-chat-width-full-about = Messages and the message field use the whole width of the window.
settings-scrollbar = Scrollbars
settings-scrollbar-about = System follows your device: on macOS the "Show scroll bars" setting, on Windows and Linux always shown.
settings-scrollbar-system = System
settings-scrollbar-always = Always
settings-scrollbar-never = Never
settings-file-tabs = File tabs
settings-file-tabs-about = Where files from the Files panel open.
settings-file-tabs-tabs = Tabs
settings-file-tabs-pane = Side pane
settings-send-key = Send messages with
settings-send-key-about = "As in pi" takes the keys from keybindings.json in pi's folder. With the key combination, Enter alone starts a new line.
settings-send-key-pi = As in pi
settings-status-bar = Status bar
settings-status-bar-about = The bar at the bottom with the model, its context and the limits of your plan.
settings-status-bar-show = Show
settings-status-bar-hide = Hide
settings-fonts = Fonts
settings-interface-font = Interface font
settings-interface-font-about = Font family of the whole interface. ".SystemUIFont" is the system font.
settings-interface-size = Interface size
settings-interface-size-about = Makes the interface bigger or smaller: its text, icons, rows and buttons. Messages and code keep their own sizes.
settings-message-size = Message size
settings-message-size-about = Text size of your messages and the agent's answers.
settings-code-font = Code font
settings-code-font-about = Font family of code blocks, tool output and inline code.
settings-code-size = Code size
settings-code-size-about = Text size of code blocks in messages and of open files.
settings-updates = Updates
settings-auto-update = App updates
settings-auto-update-about = Automatic downloads a new version in the background; you restart when you like. Ask first shows that there is one and downloads it when you click. Off only looks when you use Check for Updates, and then asks too.
settings-auto-update-auto = Automatic
settings-auto-update-ask = Ask first
settings-auto-update-off = Off

## Settings: logging pi in to a model provider

login-filter-placeholder = Find a provider…
login-pi-is-not-ready-yet = pi is not ready yet.
login-your-answer = Your answer
login-could-not-start-pi = Could not start pi: { $error }
login-done = pi can use { $provider } now.
login-done-reloaded = pi can use { $provider } now. Open sessions were reloaded.
login-done-reload-later = pi can use { $provider } now. Reload sessions (⌘⇧R) when the work is done, so they use it too.
login-could-not-answer-pi = Could not answer pi: { $error }
login-logged-out = Logged out of { $provider }. Open sessions keep using it until they reload (⌘⇧R).
login-about = Log pi in to a provider with an account or an API key, like /login in pi's terminal. pi does the sign-in and keeps the credentials in { $file }; the app never reads them.
login-asking-pi-about-providers = Asking pi about providers
login-could-not-list-providers = Could not list providers: { $error }
# How a provider that is ready got its credentials.
login-how-account = account
login-how-api-key = API key
login-how-stored = stored credentials
login-how-environment = environment or models.json
login-no-provider-yet = pi has no provider set up yet.
login-ready = Ready
# Before the row of provider buttons.
login-log-in-to = Log in to
login-more-providers = and { $count } more: type to find them
login-no-provider-matches = No provider matches. pi lists the ones it can log in to.
login-logging-in-to = Logging in to { $provider }
login-logged-in-to = Logged in to { $provider }
login-cancelled = Login to { $provider } cancelled
login-did-not-finish = Login to { $provider } did not finish
login-open-in-the-browser = Open in the browser
login-log-out = Log out
login-send = Send
login-use-an-api-key-instead = Use an API key instead
login-cancel = Cancel
login-close = Close
login-could-not-run-pi = could not run pi: { $error }
login-no-provider-list = pi did not list its providers
login-logout-failed = pi auth logout failed

## pi's version, and updates of pi and its extensions

piup-not-tested-tooltip = This app was tested with pi up to { $major }.{ $minor }.x. It should work; check for app updates.
piup-works = Works with this version of Pi GPUI.
piup-not-tested = Not tested with this app yet (tested up to { $major }.{ $minor }.x). It should work; if something breaks, check for app updates.
piup-too-new = This app supports pi { $major }.x. Update Pi GPUI first, or wait for a version that supports pi { $latest }.
piup-title = pi update
piup-update-pi = Update pi
piup-updating-pi-to = Updating pi to { $latest }
piup-check-for-app-updates = Check for app updates
piup-updating-package = Updating { $package }
piup-update = Update
piup-extension-updates = Extension updates
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label }: done.
piup-done-reloaded = { $label }: done. Open sessions were reloaded.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label }: done. Sessions where pi is working keep the previous version until you reload them (⌘⇧R).
piup-failed = { $label } failed: { $error }
# The button next to the pi version, and how its check ended.
piup-check = Check pi and extensions for updates
piup-checking = Checking…
piup-up-to-date = pi and its extensions are up to date.
piup-check-failed = Could not check for updates: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}
piup-update-all = Update all { $count }
piup-updating-extensions = { $count ->
    [one] Updating { $count } extension
   *[other] Updating { $count } extensions
}

appup-available = Pi GPUI { $version } is available
appup-title = Pi GPUI update
appup-about = It downloads in the background. When it is ready, "Restart to update" appears in the title bar.
appup-download = Download
appup-see-changes = See the changes

## Running pi

pi-not-found = pi was not found. Install pi or set its path in PI_EXECUTABLE.
pi-version-unreadable = Could not read the version of { $program }: { $details }
pi-too-old = Installed pi { $version } ({ $program }) is too old: this app needs pi { $needed } or newer. Update pi, then reopen the app.
pi-too-new = Installed pi { $version } ({ $program }) is a new major version: this app supports pi { $major }.x. Check for app updates.
# A setup names a pi that is not there.
pi-no-such-file = there is no such file
pi-could-not-run-pi = could not run pi: { $error }
pi-update-failed = pi update failed
pi-unexpected-output = unexpected output `{ $output }`
pi-exited-with = exited with { $status }
pi-timed-out = timed out and could not be stopped: { $error }
pi-no-answer = no answer within { $seconds } s
pi-exited-before-rename = pi exited before renaming the session
pi-rename-failed = rename failed
pi-process-stopped = the process has stopped
pi-process-no-input = the process does not accept input

## Updating the app

update-not-in-dev-build = updates work in the installed app, not in a development build
update-download-gone = the downloaded update is gone; it will be downloaded again
update-could-not-restart = could not restart to update: { $error }
update-app-not-found = could not find the app to relaunch: { $error }
update-could-not-relaunch = could not relaunch: { $error }; open the app again
update-unexpected-answer = unexpected answer from GitHub: { $error }
update-could-not-run-curl = could not run curl: { $error }
update-rate-limited = GitHub limits update checks from this network for now. The app tries again later by itself.
update-github-did-not-answer = GitHub did not answer: { $error }
update-no-home = no home directory
update-no-app-inside = the download has no app inside
update-wrong-app = the download is not Pi GPUI { $version } ({ $identifier } { $found })
update-cannot-write-move = could not write next to the app in { $folder } ({ $error }); move the app to a folder you can write to
update-app-does-not-run = the download has no working app: { $error }
update-wrong-version = the download is not Pi GPUI { $version } ({ $found })
update-cannot-write = could not write next to the app in { $folder } ({ $error })
update-could-not-replace = could not replace the app: { $error }
update-could-not-install = could not install the update: { $error }
update-app-has-no-name = the app has no name
update-missing-key = the download has no { $key }
update-not-signed-by-developer = the update is not signed by the developer of Pi GPUI, so it was not installed and this version stays ({ $error })
update-not-signed = Pi GPUI { $version } has no signature, so it was not installed and this version stays. A new release gets its signature when all of its builds are done.
update-signature-not-valid = the signature of Pi GPUI { $version } is not valid, so it was not installed and this version stays
update-signature-other-version = the signature of Pi GPUI { $version } is for version { $found }, so it was not installed and this version stays
update-signature-other-file = the signature of the update does not cover { $file }, so it was not installed and this version stays
update-download-changed = the download is not the file that was signed, so it was not installed and this version stays

## Deleting a session file

trash-failed = the file could not be moved to the Trash
trash-failed-recycle-bin = the file could not be moved to the Recycle Bin
trash-no-tool = no trash tool found (install gio, kioclient or trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = now
age-minutes = { $count }m
age-hours = { $count }h
age-days = { $count }d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } m { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = under a minute
until-minutes = { $minutes } min
until-hours = { $hours } hr { $minutes } min
until-days = { $days } d { $hours } h
# The limits of a subscription plan.
limit-weekly = weekly limit
limit-monthly = monthly limit
# In the bar at the bottom of the window; very little room.
status-limit-monthly = Monthly
status-limit-weekly = Weekly
status-limit-daily = Daily
status-limit-hours = { $hours }h
status-usage-context = Context { $percent }%
# In place of the cost: the model runs on this computer.
status-usage-local = Local
status-usage-tooltip = Click for the details
limit-daily = daily limit
limit-hours = { $hours }-hour limit
limit-minutes = { $minutes }-minute limit

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" must be a list of setups.
setups-no-name = Setup { $number } in "pi_setups" has no "name" and was left out.
setups-duplicate = There are two setups named "{ $name }"; the second was left out.
setups-project-twice = { $project } is listed in the setups "{ $first }" and "{ $second }"; it runs on "{ $first }".
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = The pi setup changed for { $projects }. Reload its sessions (⌘⇧R) when pi is done, so they use it.
# The section of Settings.
setups-title = pi setups
setups-about = A setup says how pi runs for its projects: which pi, and which agent folder with its own accounts, settings and extensions. A project that is in no setup runs on the default pi. Variables and arguments for pi are set in settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Default
# The menu of a project in the sidebar.
setups-menu-title = Run this project on
setups-manage = Manage setups…
setups-new = New setup
# The name a new setup gets.
setups-new-name = Setup { $number }
setups-remove = Remove setup
setups-field-name = Name
setups-field-agent-dir = Agent folder
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = The pi found on the system
setups-projects = { $count ->
    [one] { $count } project
   *[other] { $count } projects
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variables: { $variables }, arguments: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Accounts of

## Setups on other machines

# Section on the Settings page: machines that run pi for the app, reached with ssh.
remote-title = Other machines
remote-about = pi runs on another machine and the app connects to it with ssh. pi goes on working there when you close the app or lose the connection. Signing in with ssh must work without a password. On the first connection the app puts a small helper program into ~/.pi-gpui on that machine; deleting the folder removes it.
remote-new = Add machine

# What comes after "ssh": a name from ~/.ssh/config or user@address.
remote-field-host = Address for ssh
remote-field-pi-placeholder = pi, as found on that machine
remote-connected = Connected to { $host }
remote-connecting = Connecting to { $host }…
remote-installing = Setting up { $host }…
remote-retry = Connect again
remote-reload = Reload pi and the open sessions on this machine
remote-goes-on = pi goes on working on { $host }. The green dot in the sidebar shows it; you can stop it there.
remote-add-project = Add project
remote-no-projects = No projects yet
remote-folder-placeholder = Folder on that machine
# The dialog that chooses a folder there. $name is the name of the setup.
remote-folder-title = Add a project on { $name }
# In place of the version in the sidebar; very little room.
remote-no-pi = no pi

# The panel of a machine, opened from its row in the sidebar.
machine-panel-open = Status, sessions and updates of this machine
# Under a number: how many pi processes there do this.
machine-panel-working = Working
machine-panel-asking = Waiting for you
machine-panel-idle = Idle
machine-panel-system = System
# Since when the machine is on; the value is one of the three times below.
machine-panel-uptime = Running for
# Busy cores on average over the last minute.
machine-panel-load = Load
machine-panel-load-of = { $load } of { $cores } cores
machine-panel-memory = Memory used
machine-panel-disk-free = Disk free
# An amount of memory or disk, like "8 GB of 16 GB".
machine-panel-of = { $part } of { $total }
machine-panel-days = { $days } d { $hours } h
machine-panel-hours = { $hours } h { $minutes } min
machine-panel-minutes = { $minutes } min
machine-panel-check = Check for updates
machine-panel-reload = Reload pi
machine-panel-old-helper = The helper on this machine is from an older version of the app. It is replaced when you press Reload pi while nothing is working here.

remote-not-a-folder = That is not a folder.
remote-offline-title = No connection to { $host }
remote-chip-offline = { $host }: no connection
remote-try-in-a-terminal = Try it in a terminal
remote-setups-not-a-list = "remote_setups" must be a list of setups.
remote-setups-no-host = Setup { $number } in "remote_setups" has no "host" that ssh can use, so it is left out.
remote-upload-failed = { $file } could not be copied to { $host }: { $error }
remote-upload-folder = { $file } is a folder. Only files can be attached to a session on another machine.
remote-upload-too-big = { $file } is too big to attach. Files up to 100 MB can be copied to another machine.

# Above the message field while the connection is lost.
remote-chat-offline = No connection. pi goes on working on { $host }; connecting again…
remote-chat-sending = Sending
remote-chat-cut-off = pi stopped while there was no connection, before it was done. Tell it to go on.

# $reason is a sentence from below or ssh's own words.
machine-not-connected = No connection to { $host }: { $reason }
machine-no-answer = { $host } does not answer.
machine-lost = The connection to { $host } was lost.
machine-no-login = { $host } refused to sign in. ssh must work with a key, without a password.
machine-unknown-host-key = ssh does not know the key of { $host } yet. Connect once with ssh in a terminal and confirm it.
machine-no-ssh = ssh could not be started: { $error }
machine-other-version = { $host } has a helper of another version of the app that is still working. Update the app on both computers.
machine-unknown-system = { $host } runs { $system }. pi can run there for the app only on macOS and Linux (x86_64 and arm64).
machine-program-missing = The helper for { $target } is missing from this build of the app.
machine-install-failed = The helper could not be started on { $host }.
machine-pi-gone = pi stopped while there was no connection, for example because the machine was restarted. The session is saved; reload it to go on.

# After "pi stopped": why.
machine-pi-taken = This session was opened in another window or on another computer.
machine-wrong-project = This project is on a machine that no setup names any more.
pi-not-found-there = pi was not found on { $host }. Install it there, or set its path in Settings.

# Workbench additions
settings-mention-color = File mentions
settings-mention-color-about = Highlight color for @ file references in messages. Any hex color can be set in settings.json.
settings-mention-color-accent = Accent
settings-mention-color-blue = Blue
settings-mention-color-green = Green
settings-mention-color-amber = Amber
settings-mention-color-purple = Purple
settings-mention-color-red = Red
chat-commands-and-skills = Commands & skills (/)
chat-menu-clone = Clone session
chat-menu-copy-last = Copy last answer
chat-menu-export-html = Export HTML
chat-menu-session-info = Session info
chat-queue-followup = Queue follow-up
chat-shell-mode = Shell mode (!command)
chat-shell-placeholder = Run a shell command in this project…
chat-steer = Steer
notify-needs-input = Waiting for your input
notify-needs-input-title = Waiting for your input: { $title }
notify-run-finished = Finished responding
settings-behavior = Behavior
settings-notify-on-complete = Completion notifications
settings-notify-on-complete-about = Send a desktop notification when a run finishes or needs input while the window is unfocused.
titlebar-session-actions = Session actions
changes-ask-review = Ask agent to review file
changes-ask-review-all = Ask agent to review all changes
changes-branch = Current branch: { $branch }
changes-commit = Commit
changes-commit-placeholder = Commit message…
changes-commit-staged = Commit ({ $count })
changes-commit-tooltip = Commit staged changes
changes-committed = Changes committed.
changes-committed-hash = Committed { $hash }.
changes-discard = Discard
changes-discard-confirm = Discard uncommitted changes in { $path }?
changes-discard-file = Discard changes
changes-none-staged = Nothing staged
changes-stage-all = Stage all changes
changes-stage-before-commit = Stage at least one file before committing.
changes-stage-file = Stage file
changes-staged-count = { $count } staged
changes-suggest-commit = Draft commit message
changes-unstage-all = Unstage all changes
changes-unstage-file = Unstage file
palette-cmd-quick-open = Quick open file…
palette-cmd-reload-sessions = Reload sessions
palette-commands-placeholder = Type a command, session, or @file…
palette-files-placeholder = Open a file in this project (or type > for commands)…
palette-footer-hint = ↑↓ navigate · Enter open · Esc close · > commands · @ files
palette-group-app = App
palette-group-files = Files
palette-group-session = Session
palette-group-view = View
palette-indexing-files = Indexing project files…
palette-new-in-project = New session in { $project }
palette-no-matches = No matching results
palette-no-project = Open a project first to browse files
palette-tab-commands = Commands
palette-tab-files = Files
resources-about = Read-only view of { $folder } and active project .pi config.
resources-endpoint-offline = Offline
resources-endpoint-online = Online · { $ms } ms
resources-endpoint-online-models = Online · { $ms } ms · { $count } models
resources-endpoint-remote = Remote
resources-extensions-empty = No extensions or packages installed.
resources-extensions-title = Extensions & Packages
resources-loading = Inspecting pi configuration…
resources-mcp-empty = No MCP servers configured in mcp.json.
resources-mcp-title = MCP Servers
resources-models-empty = No custom or local providers configured in models.json.
resources-models-title = Local & Custom Models
resources-open-agent-dir = Open pi agent folder
resources-scope-global = Global
resources-scope-project = Project
resources-skills-empty = No skills or prompt templates found.
resources-skills-title = Skills & Prompt Templates
resources-title = Extensions, Skills, MCP & Models
titlebar-command-palette = Command palette
chat-mode-ask = Ask
chat-mode-ask-tooltip = Ask approval mode: confirm edits and shell commands before running. Click to cycle (Auto / Ask / Plan).
chat-mode-auto = Auto
chat-mode-auto-tooltip = Auto mode: run tools without confirmation. Click to cycle (Auto / Ask / Plan).
chat-mode-plan = Plan
chat-mode-plan-tooltip = Plan mode: read-only analysis; blocks edits and shell commands. Click to cycle (Auto / Ask / Plan).
checkpoint-already-matches = Workspace files already match this checkpoint.
checkpoint-checking-diff = Comparing files with checkpoint…
checkpoint-confirm-title = Restore workspace files to before this message?
checkpoint-files-will-change = { $count } file(s) will be reverted: { $files }
checkpoint-restore-and-rewind = Restore files & rewind chat
checkpoint-restore-failed = Could not restore checkpoint: { $error }
checkpoint-restore-only = Restore files
checkpoint-restore-tooltip = Restore files to checkpoint before this turn
checkpoint-restored = Restored { $count } file(s) from checkpoint.
mission-active-sessions = Open Sessions
mission-no-open-sessions = No open sessions yet. Start one from the sidebar or press New session.
mission-recent-sessions = Recent Sessions
mission-stat-projects = { $count } projects
mission-stat-ready = { $count } ready
mission-stat-running = { $count } running
mission-stat-waiting = { $count } waiting
mission-status-waiting = Waiting for input
mission-subtitle = Live overview of active, waiting, and recent agents across all projects.
mission-title = Mission Control
panel-terminal = Terminal
terminal-clear = Clear screen (Ctrl+L)
terminal-copy = Copy visible terminal text
terminal-exited = Shell exited
terminal-exited-code = Shell exited ({ $code })
terminal-restart = Restart shell
terminal-new-tab = New terminal tab
terminal-close-tab = Close terminal tab
terminal-spawn-failed = Could not start shell: { $error }
worktree-badge-tooltip = Git worktree { $branch } (main repo: { $repo }). Click for actions.
worktree-commit-first = Commit or discard uncommitted changes in this worktree before merging.
worktree-created = Created isolated worktree on branch { $branch }.
worktree-creating = Creating isolated git worktree…
worktree-failed = Could not create worktree: { $error }
worktree-main-dirty = The main repository has uncommitted changes. Commit or stash them before merging.
worktree-merge-back = Merge branch into main repo
worktree-merged = Merged { $branch } into main repo ({ $summary }).
worktree-merging = Merging { $branch } into main repository…
worktree-needs-commit = Repository needs at least one commit before creating a worktree.
worktree-new-session = New worktree session
worktree-remove = Remove worktree
worktree-removed = Removed worktree { $branch }.
worktree-stop-before-remove = Stop running sessions in this worktree before removing it.
worktree-view-changes = Open Changes panel
status-usage-unlimited = Unlimited
status-usage-unlimited-local = Unlimited (local)
status-usage-tokens = { $tokens } tok
limit-quota = quota limit
status-limit-quota = Quota
changes-branch-none = No branch commits ahead of { $base }.
changes-ci-failed = { $count } failed
changes-create-pr = Create PR
changes-create-pr-tooltip = Create or open a pull request on GitHub
changes-discard-hunk = Discard this hunk
changes-discard-hunk-confirm = Discard hunk #{ $hunk } in { $path }? This cannot be undone.
changes-fix-ci = Fix CI
changes-fix-ci-tooltip = Ask the active agent to investigate and fix failing CI checks
changes-open-in-editor = Open in external editor
changes-pr-checking = Checking PR…
changes-pr-created = Pull request created
changes-publish-branch = Publish
changes-publish-branch-tooltip = Push { $branch } and set upstream tracking
changes-push = Push
changes-push-ahead-behind = Push branch ({ $ahead } ahead, { $behind } behind)
changes-push-tooltip = Push committed changes to remote
changes-pushed-branch = Pushed { $branch }
changes-scope-branch = Branch
changes-scope-branch-tooltip = Show all branch commits vs { $base }
changes-scope-working = Working
changes-scope-working-tooltip = Show uncommitted working-tree changes
changes-stage-hunk = Stage this hunk
changes-unstage-hunk = Unstage this hunk
changes-view-split = Split
changes-view-split-tooltip = Side-by-side diff view
changes-view-unified = Unified
changes-view-unified-tooltip = Unified diff view
