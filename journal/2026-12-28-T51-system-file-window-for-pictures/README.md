# T51: Pick a place in the system's own file window

It works for both Save As PNG and Save As Image, on Linux with the GTK file window. One small bug found and filed: B35.

## How

- Debug build. The sample page opened with `openscrap --editor`.
- A private headless sway at 1280 x 900, with its own D-Bus session (`dbus-run-session`), its own `XDG_RUNTIME_DIR` and its own home folder.
- xdg-desktop-portal set to gtk in `portals.conf`, so nothing opened on the desktop.
- `WAYLAND_DISPLAY` was passed on with `dbus-update-activation-environment`, from sway's config.
- Mouse: `research/gui-stack/vpointer`, a scratch copy with right-click and click added. Not committed.
- Keys: `wtype`.
- Screenshots: `grim`. Looked at, not kept in git.

## Save As PNG (text object, right-click menu)

- The window opens in Pictures with "My Scrapbook - Text.png". Only PNG is offered.
- Went to Documents, typed "title", saved `Documents/title.png` (1400 x 240, RGBA, just the text).
- Same name with no ending again: GTK does not ask. openscrap asks. No keeps the file.
- "title.png" again: GTK asks. Replace overwrites. openscrap does not ask again.
- Cancel saves nothing and returns to the page.

## Save As Image

- Browse opens in Pictures with "My Scrapbook - Page 1.jpg".
- Kinds in the list: JPG, PNG, TIF. JPG is first.
- Went to Documents, typed "page". The place came back into Output filename. OK saved `page.jpg` (2400 x 2400, looks like the page).
- "page.jpg" again: GTK asks. Then OK saves with no second question.
- "page" again: openscrap asks on OK.
- Cancel in the file window keeps the form as it was.
- "other.png": Image type switches to PNG, and a PNG is written.
- A folder that cannot be written to (`/`): "The picture could not be saved", with the reason. The window comes back.

## Answers F55's open question for GTK

- GTK does not add the ending. openscrap does.
- GTK asks before it overwrites. openscrap does not ask again.

## Found

- The kind list bug: picking PNG in the list and typing a name with no ending gives a JPG. The Save As Image window shows Image type JPG before OK, so nothing is lost.
- Filed as B35.

## What failed on the way

- Clicks ran ahead of the file window when the machine was busy. Some steps were repeated with longer waits.
- Return in GTK's kind list did nothing in the headless session. A mouse click worked.

## Not verified

- Windows and macOS file windows. This machine is Linux only.
- The KDE file window.
- Yes in openscrap's own overwrite question was not clicked here. For PNG only No was clicked. For Save As Image the question was only seen, then No.
- Publish To > Images' folder window. Not part of this task.
- Picking TIF in the real window.
- No automatic test added. It needs a compositor and a portal, which CI lacks.
