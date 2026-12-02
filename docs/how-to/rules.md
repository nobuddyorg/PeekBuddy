# Get told when something specific happens

A rule watches the stream of changes and tells you when it sees a pattern: a
config file changed, a folder saw a burst of deletes. Everything stays on this
PC: a toast, a tray balloon, or a program you chose. There is no email, no
webhook and no network action.

**Notifications.** By default a rule shows a tray balloon. Tick "Show
notifications as Windows toasts" in Settings (or set
`[general] desktop_notifications = true`) to get toasts instead. That adds a
`PeekBuddy` shortcut to your Start menu, which Windows needs to show toasts
for a program that is not installed; switching it off removes the shortcut.
The change takes effect the next time the engine starts. If a toast cannot be
shown, the balloon is used. Edit rules in Settings, under Notifications, or
in `settings.toml`. Rules are read when the engine starts: a rule you add or
change takes effect the next time PeekBuddy starts, and Settings says so when
you save. In Settings a rule's watches are ticked by their folders and its
kinds picked as chips; ticking none means every watch or every kind. A form
with unsaved changes stays as it is when you switch tabs; **Discard** next to
**Save** goes back to what is saved.

Rules live in `settings.toml` as `[[rule]]` tables (all keys are in the
[settings reference](../reference/settings.md)).

```toml
[[rule]]
name = "Config changed"
watches = ["docs"]          # watch ids; leave out for every watch
glob = "*.toml"             # leave out for every path
kinds = ["modified"]        # leave out for every kind of file change
threshold = 1               # matches needed ...
window_s = 10               # ... within this many seconds
cooldown_s = 60             # quiet time after the rule fired
```

## When a rule fires

A rule fires when `threshold` matching changes fall within `window_s`
seconds. After it fires it stays quiet for `cooldown_s`; the matches that
come meanwhile are only counted, and the next notification says "N more
matches". The notification says what happened to which file ("modified:
config\app.toml", a long path with its middle left out) and how many matches
it stands for; clicking the tray balloon opens PeekBuddy. Rules see the live
stream of changes: the rows a reconcile walk finds after a gap
(`reconciled_*` kinds) do not go through them, and a rule that names such a
kind is refused (#626). A rule never changes or hides the events it looks at, and a slow
notifier never slows capture: when the queue to it is full the notification is
dropped and counted as suppressed.

Over all rules at most six notifications a minute are shown; the rest are
counted and not shown. Programs are not affected by this cap, only by each
rule's cooldown.

## Run a program

```toml
[[rule]]
name = "Mass delete"
kinds = ["deleted"]
threshold = 50
window_s = 10
toast = false

[rule.command]
argv = ['C:\tools\alert.exe', "%path%", "%kind%"]
timeout_s = 15
confirmed = true
```

**Read this before you turn it on.** File names are chosen by whoever writes
into the watched folders, and a rule hands them to your program. PeekBuddy
protects the command line: the program is started directly (never through
`cmd.exe`), `%path%`, `%kind%`, `%root%` and `%ts%` are only replaced when they
are a whole argument, and each one stays exactly one argument whatever the
name contains. What your program does with that argument is up to it: do not
pass it on to a shell, do not delete or run what it names without checking it.
A program that writes into a watched folder can fire its own rule; the
cooldown and a one-instance-per-rule limit stop that from running away.

`confirmed = true` is required; without it the file is refused.

The program must be a full path. It runs with your rights, in a job object
that is killed after `timeout_s` and when PeekBuddy stops.
