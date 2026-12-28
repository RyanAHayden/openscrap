# B39: Help subheadings drawn, not marked

In the Help window, lines starting "### " in docs/help.md showed the three # marks as text. Now they are drawn as subheadings.

## What changed

- The Help window now draws "### " lines as subheadings. Example: "### Auto-saves" under Preferences.
- src/app/help/page.rs: the drawing of a topic's text. Subheadings use the same 15-point heading font as a submenu's name in the help's menu topics, with a little space above.
- docs/help.md is unchanged.

## Tests

- New test `subheadings_show_no_marks` in tests/app_help.rs.
  - It reads every "### " line of docs/help.md, opens its topic and looks for the words with no "#".
  - It also asserts that Preferences has Auto-saves.
- Before the fix (main's src, commit 756316f): the test failed. `tests/app_help.rs:150: Text Properties has no subheading Settings tab`.
- After the fix: the test passes. All 11 tests of app_help pass.
- The picture test help_and_about_are_drawn now also draws the Templates topic. Templates has subheadings near its top. The picture is at target/tmp/help-shots/Templates.png.

## Not verified

- none.
