# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content. Now: recreate the original's whole interface and everything it does, so a person can make, edit, save, print and publish a scrapbook without the original. research/ui-inventory.md is the checklist: done means every box is ticked, or has a written reason why not. Parity first, then improvements (extras).

### Next
- [ ] **F28** Real app window: `openscrap` with no arguments opens it (today it prints the version; keep that as --version), with the original's eight menus. One command table holds every menu item's name, shortcut, status help and whether it is enabled; menus, toolbars and shortcuts all read it. Each menu's actions live in a file of their own (file, edit, align, page, object, effects, view, help) so later tasks do not share files; items not built yet are greyed. Undo, Redo, Caption, Ribbon Text, Previous and Next Page work now. Fields, order and defaults: research/ui-inventory.md sections 1 and 2. Look: compare a picture of ours with context/screenshots/R4 and R8; draw our own icons, never copy the original's artwork into git. Check: tests/app_menus.rs opens each menu with egui_kittest, finds every item in order with its shortcut, and runs Undo by menu and by key. | files: src/main.rs, src/lib.rs, src/app.rs, src/app/**, src/editor.rs, src/editor/add.rs, tests/app_menus.rs, tests/smoke.rs, README.md | ui: yes
- [ ] **F29** Standard, Common and Align toolbars with icons and tooltips, run from the command table; Align is off by default; right-click the toolbar area to show or hide each. Replaces the two text buttons. Fields, order and defaults: research/ui-inventory.md section 3. Look: compare a picture of ours with context/screenshots/R4 and R8; draw our own icons, never copy the original's artwork into git. Check: tests/app_toolbars.rs finds every button by tooltip in order, clicks Caption, and turns Align on. | files: src/app/toolbars.rs, src/app/icons.rs, src/app.rs, src/editor/add.rs, tests/app_toolbars.rs | after: F28 | ui: yes

### Follow-ups

### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
