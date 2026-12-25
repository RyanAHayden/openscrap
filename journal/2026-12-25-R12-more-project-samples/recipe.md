# Recipe: drive the original under a private Xwayland (R12)

1. Copy the prefix if another task may use it: `cp -a --reflink=auto context/wine-full context/wine-<task>`. One prefix means one wineserver and one display.
2. `WAYLAND_DISPLAY=wayland-1 Xwayland :19 -geometry 1600x1000 &`. The Hyprland window is tiled and small. Make it big:
   `export HYPRLAND_INSTANCE_SIGNATURE=<the dir name in /run/user/1000/hypr>`, find the window with `hyprctl clients -j`
   (class `org.freedesktop.Xwayland`, title `Xwayland on :19`), then
   `hyprctl dispatch 'hl.dsp.window.move({ workspace = "9", window = "address:0x..." })'`,
   `hyprctl dispatch 'hl.dsp.window.float({ action = "enable", window = "address:0x..." })'`,
   `hyprctl dispatch 'hl.dsp.window.resize({ x = 1700, y = 1100, exact = true, window = "address:0x..." })'`
   (Hyprland's Lua dispatch syntax). The root size may change again later; dialogs still fit if it stays above 1181x643.
3. `DISPLAY=:19 WINEPREFIX=$PWD/context/wine-<task> wine "C:\Program Files (x86)\Scrapbook MAX! 2.0\Scrapbook MAX!.exe"`. Main window 1181 wide.
4. Input with python-xlib XTEST on `:19`; screenshots with `DISPLAY=:19 import -window root r.png`. Keys need the focused control: click the field first.
   Shift is needed for `& " _ : ! ( ) >`; `<` is the unshifted `less` key. Do not add spare key codes (they shadow the real ones in `keysym_to_keycode`).
5. Coordinates that held (window at 0,0): toolbar y=67: New 24, Save 84, Photo 365, Embellishment 396, Paper 426, Caption 461, Ribbon 491, Journal 521, Add page 623.
   Menus y=38: File 25, Edit 62, Page 146, Object 193, Effects 245. Dialogs open near the middle; take a screenshot before clicking OK.
6. Stop with `WINEPREFIX=<yours> wineserver -k` and `kill <your Xwayland pid>`. Never match by name.
