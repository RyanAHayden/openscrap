# T50: Customize > Keyboard with a Mac's keys, on Linux

F62's skipped check passes in the real window, with a Mac's keys. On a Mac, Control without Command is refused, and Command keys are taken. macOS itself was not run. No product code changed. One flaw found and filed as B34.

## What I did

- Why this stands in for a Mac: egui-winit 0.38.1 (src/lib.rs, ModifiersChanged) turns held keys into egui's modifiers by `Context::os()` at run time. It does not use the OS the build was made for. With the OS set to Mac, Super is Command and Control is its own key, by the same lines that run on a Mac.
- Built the debug app with one temporary line in src/app/window.rs: `ui.ctx().set_os(egui::os::OperatingSystem::Mac)`. The line was taken out again and not committed.
- Ran it in a private headless sway with a rootful Xwayland, driven by xdotool.
- Steps and results in the real window:
  - Right-click a toolbar, then Customize..., then Keyboard. Picked File > New, then clicked in the shortcut box.
  - Control+J: "Hold Command, not Control." Assign is greyed.
  - Super (Command)+J: "Currently not assigned." Assign is lit.
  - Assign: added to Key assignments. The settings file got `shortcut File > New = Ctrl+N, Ctrl+J`.
  - After Close: Control+J did nothing. Command+J opened Create New Scrapbook.
  - Looked at the pictures.
- New test: tests/app_customize_mac.rs, with egui_kittest. It does the same checks. It also refuses Control+Shift and Control+Alt. The assigned Command key runs its command, and Control does not.
- Machines considered:
  - The MacBook is off limits to agents (see ACCESS.md on the desktop).
  - The NAS is Linux and the VM is Windows, so neither runs macOS.
  - The iOS Simulator runs iPhone apps, not Mac windows.
  - GitHub's hosted Mac runners were not used. The repo is private, so they would use the owner's paid minutes. Nobody asked for that.

## What failed or misled

- The first try at the shortcut box never got the keyboard. This display has no window manager, so the window had no focus. `xdotool windowfocus` fixed it. Not an app fault.
- Found: on a Mac the app still writes Command as "Ctrl+". This is in the shortcut box, Key assignments, menus and ScreenTips. But the refusal says "Hold Command, not Control.". Filed as B34 (plan/TODO.md, low).

## Not verified

- macOS itself:
  - That macOS passes these keys to the window as winit reports them.
  - The keys macOS keeps for itself, such as Command+Q and Command+H.
  - Needs a person with a Mac.
- Command+C, Command+X and Command+V were not pressed in the real window with Mac keys. F62's test covers the Paste event only.
