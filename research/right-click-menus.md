# Right-click menus (F34)

Two menus open on a right-click. The page's menu opens on the bare page or the grey stage. An object's menu opens on an object.

Code: `src/app/context_menus.rs` (the two menus), `src/editor/right_click.rs` (what the right-click selects, Paste at the pointer, Unlock, Restore aspect).

## From the notes

- Page menu rows, in order: Paste, Photo..., Embellishment..., Paper Scrap..., Caption..., Ribbon Text..., Journal Text, Save As Image..., Settings... (`research/ui-inventory.md`, section 4).
- Object menu rows: Properties, Cut, Copy, Delete, Align, Arrange, Group, Ungroup, Lock, Pin, Unpin, Restore aspect, Save As PNG... (same section).
- Effects (a submenu with the Effects menu's items) comes after Arrange, and Clear image before Restore aspect. Both only for a photo or an embellishment (`research/ui-inventory.md`, sections 2 and 4; F81).
- Bendable is in the object menu only for text objects (`research/project-format.md`, "Right-click menu entries seen").
- Paste from the right-click menu puts the object where you right-clicked (User's Guide, noted in `research/ui-inventory.md`, section 6).
- A locked object is unlocked from its right-click menu (help text, noted under Edit > Lock in `research/ui-inventory.md`, section 2). Not verified in the original.

## Openscrap's own decisions (the notes are silent)

Rows and lines:
- Lines split the object menu into groups: Properties | Cut, Copy, Delete | Align, Arrange, Effects | Group, Ungroup | Lock, Pin, Unpin | Clear image, Restore aspect (and Bendable, for a text) | Save As PNG...
- The page menu has lines after Paste, after Paper Scrap, after Journal Text and before Settings.
- When a selected object is locked, Unlock takes Lock's place in the same row. It unlocks every selected object and keeps the selection.

Right-click and the selection:
- A right-click on an object selects that object alone.
- A right-click on an object that is already selected keeps the selection. That object becomes dominant, and the others stay selected.
- A right-click on a handle of the dominant object picks that object, unless the selection is drawn as one box (several objects with Shift).
- A right-click on the bare page or the grey stage deselects everything and opens the page's menu.
- A right-click under an open window or dialog opens no menu.

Right-click on bent text (F48):
- The text must be selected first.
- A right-click within 4 points of its line (ribbon text's curve, or a bendable caption's top or bottom line) adds a control dot at the nearest place on the line. No menu opens. It is one Undo step.
- A right-click on a dot or on the words opens the object's menu, as before.

Locked objects:
- A locked object counts for a right-click, so its menu can unlock it. A left click goes through a locked object.
- Exception: a locked object that covers the whole page is the page's backdrop. A right-click there opens the page's menu.
- With a mixed selection, locked and not, the menu has Unlock only.
- Restore aspect also works on a selected locked object, as the arrow keys do.
- To reach the backdrop's own menu, use Edit > Unlock All, or select it with Edit > Select > Inverse and right-click.

Paste at the pointer:
- The top-left corner of the upright box round everything pasted goes to the point where you right-clicked.
- The pasted objects keep their spacing from each other.
- It is one Undo step.
- Edit > Paste does not use the pointer. It pastes at the usual offset.

Restore aspect:
- It works on selected photos, embellishments and paper scraps that are not pinned and show a picture that is found.
- It sets the height to the width times the shape of the part of the picture shown (after the crop).
- Width, turn and top-left corner stay. Only the height changes.
- Groups, texts, plain-colour papers, pinned objects and frames with no found picture are left alone.
- It is greyed when no selected object qualifies.
- It makes no Undo step when nothing changes (the shape already matches to a hundredth of a page pixel).
- The original's rule was never measured.

Clear image (F81):
- It works on every selected photo and embellishment that has a picture and is not locked. Pinned ones count.
- It is greyed when no selected object qualifies.
- The object becomes an Empty photo frame in the same place. An embellishment does too, so a double-click can fill it.
- Its transparency, shadow and (a photo's) shape stay.
- The crop, flips, eraser and Adjust color go with the picture.
- An embellishment's shape goes too, since it was never shown.
- Groups and other kinds are left alone.
- It is one Undo step.

Greyed rows:
- Paste is greyed with nothing copied.
- Bendable is ticked and greyed for ribbon text, which always bends. It is greyed for journal text. It works for any caption that is not locked (F48; see research/bending.md). Journal Text is not greyed (F47).
- Properties is greyed with nothing selected, and for a locked object. A photo, embellishment, paper scrap or text opens its window (F45, F47).
- Other rows are greyed by their own rules, as on the menu bar.
- Effects is greyed by its own rules, as on the menu bar. F81 built the submenu, F52 built its items, and F53 built Eraser, so all Effects items are built.

Closing:
- A pick runs the command and closes the menu.
- A click on a greyed row does nothing and leaves the menu open.
- A click outside the menu closes it.
- If the object goes away while its menu is open (for example, Delete from the keyboard), the menu closes.
