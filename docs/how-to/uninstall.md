# Uninstall PeekBuddy

PeekBuddy has no installer, so there is no entry under **Installed apps**.
It leaves at most four things behind; this page lists them.

1. **Quit it.** Close the viewer window, then right-click the tray icon and
   choose **Quit**.
2. **Autostart.** If you ticked **Start with Windows**, turn it off in the
   Settings tab first, or delete the value `PeekBuddy` under
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. **Settings > Apps >
   Startup** shows the same entry.
3. **Start-menu shortcut.** With desktop notifications on, PeekBuddy keeps a
   shortcut `PeekBuddy.lnk` in your Start menu (it gives the notifications
   their name and icon). Turning notifications off removes it; or delete it
   from `%APPDATA%\Microsoft\Windows\Start Menu\Programs`. A shortcut of that
   name that someone else made is never touched.
4. **The data folder.** `%LOCALAPPDATA%\nobuddy\PeekBuddy` holds the log,
   `settings.toml`, the logs and your exports. Deleting it deletes the
   history; it cannot be brought back. In [portable mode](portable.md) the
   folder is `data` next to the exe, together with `peekbuddy.portable`.

Then delete `peekbuddy.exe`. PeekBuddy installs no service, driver or
scheduled task, and changes no system settings.
