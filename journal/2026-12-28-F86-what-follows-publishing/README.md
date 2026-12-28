# F86: The finished box opens what was published, and the scrapbook remembers the place

## What changed

- After Publish To > Images, PDF or HTML, the "Publish Complete" box has "Open output folder", ticked at first.
- PDF also has "Open PDF file", not ticked at first.
- OK opens what is ticked, in the system's program.
- The place is saved in the project file's PublishLocations on the next Save. Each kind keeps the others' places.
- Publishing to the place the file already holds is no change, so Save stays off.

## Decisions

- "Open PDF file" starts unticked. Why: the research says only that the box has it, and one thing opening is less surprising than two.
- The ticks stay as set until openscrap is closed, as in Export Template's box.
- Save As Image, Save As PNG, printing to a file, and a stopped or failed publish keep no place and have no ticks.
- A repeat publish to the same place is no change. Why: the saved file would be the same, so there is nothing to ask about.
- Undo does not take the place back.

## Code

- `src/app/publish_images.rs`: the Publish Complete box, the two ticks, and the place noted for each kind.
- `src/app/publish_pdf_html.rs`: PDF and HTML use the same finish step.
- `src/app/templates.rs`: the Export Complete box is now shared as `complete`, and `open_outside` opens a file or folder without waiting.
- `src/editor.rs` and `src/editor/pages.rs`: the place is read on open, noted on publish, and counted in whether the scrapbook has changed.
- `src/project_model.rs`: reads and writes the place in the project file's PublishLocations.

## Tests

- `tests/app_publish_done.rs`: 5 tests, all pass.
- `tests/app_export_images.rs` and `tests/app_publish_pdf_html.rs`: each now sets `help.open_file` to do nothing, so they open no windows.

## Next idea

- Offer the remembered place the next time you publish, instead of the usual folder.

## Not verified

- Windows and macOS opening the folder and the PDF. Only Linux was run here. The same opener is used as for Export Template.
- Whether the original ticks "Open PDF file" at first.
- Whether the original counts a repeat publish to the same place as a change. The research is silent on both.

## Real-window run

Set up as in the T51 journal: a private headless sway at 1280 x 900, with its own D-Bus session and home folder.

- The sample page, never saved. File > Publish To > PDF, Enter.
- The box "Publish Complete" came, with "Open output folder" ticked and "Open PDF file" not. Save was on.
- Ticked "Open PDF file", then OK. The file manager opened on the scrapbook's folder in Published Files, and the PDF opened in the PDF viewer, both through `xdg-open`.
- The sample page has no page tabs until it is a scrapbook. Publishing makes it one, so the tab "Page 1" shows from then on, as after Page > Add.
- Images and HTML were not clicked through here. The tests cover them, with a stand-in for the system's opener.
