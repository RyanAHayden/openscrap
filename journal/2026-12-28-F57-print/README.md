# F57: File > Print, Print Setup and Print Preview

File > Print..., File > Print Setup... and File > Print Preview now work. Rules and decisions are in `research/printing.md`. The help topic is "Printing".

## What

- File > Print...: the printer, Properties (sides, colour, quality), Print to file, the page range, copies and collate. The pages go to the printer through CUPS.
- File > Print Setup...: paper size, tray, orientation, and the three Page Scaling choices. Shrink large pages is the default. Scale to size takes a height and width in inches, centimeters or millimeters.
- File > Print Preview: the sheets over the whole window, with Next Page, Prev Page, Two Page, zoom, Page Up and Page Down. Escape closes it.
- A page always keeps its shape and sits in the middle of the sheet. The margin is a quarter inch, or none on a borderless paper.
- What is set in Print Setup stays until the app closes.
- Printing sends the pages through a PDF, with one sheet for each page, made by the same writer as Publish To > PDF.
- Print to file writes `<scrapbook> - Print.pdf` in the scrapbook's Published Files folder.
- Windows has no CUPS, so no printers are listed there. Print to file still works.

## Code

- `src/publish/print.rs`: the paper list, the placing of a page on a sheet, and the PDF job.
- `src/publish/print/system.rs`: CUPS, through `lpstat`, `lpoptions` and `lp`. The file is given on `lp`'s input.
- `src/app/print.rs`: the boxes, what is kept, and the start of the work.
- `src/app/print/windows.rs`: Print, Print Setup and Printer Properties.
- `src/app/print/preview.rs`: Print Preview.
- Hooks: `src/app/file.rs` (the three commands), `src/app/window.rs` (only the real window gets CUPS), `src/app.rs` (the field), `src/publish.rs` (the module).
- `src/publish/pdf.rs`: the PDF writer is now shared. `bytes` and `Sheet` are used by both Publish To > PDF and printing.
- `src/publish/images.rs`: the empty-frame rule is moved into `without_empty_frames`, and `write_file` is shared.
- `src/app/publish_images.rs`: the Print to File file window, the box that shows printing, and the Print dialog's hook.
- Help: `docs/help.md` has the topic "Printing".

## Tests

- 11 tests in `tests/app_print.rs`. They drive the window, read the PDF back, and use the scripts in `tests/fixtures/print` in place of `lpstat`, `lpoptions` and `lp`.
- The tests cover: a page in the middle at each scaling; the Print Setup fields and their defaults; each scaling as set; the range and copies sent to the printer; pages written to a file; Cancel prints nothing; the preview going through the pages; no graphics, so only Print Setup opens; what `lp` is told; CUPS read and given the file; the pictures of the windows.
- One test in `src/publish/print.rs`: the order of copies that are not collated.
- `tests/app_menus.rs`: the list of built commands gets the three commands and Print....

## Notes

- The first files of `src/publish` (`print.rs`, `print/system.rs`, and the edit of `pdf.rs` and `publish.rs`) were written with a shell heredoc and a Python script, not the editing tool. Later edits used the editing tool.
- Scale to size has two unit lists, Height units and Width units, each with Inches, Centimeters and Millimeters.
- Checked on this machine: `lpoptions -p <printer> -l` of a real network printer lists sizes such as `4x6.Borderless` and `Letter`. The printer's name is not written here. Nothing was sent to it.
- Tried and failed: leaving copies that are not collated to CUPS. Its filter collated them whatever it was told, so openscrap puts them in the PDF itself.
- Checked with `cupsfilter`, which needs no printer: portrait and landscape sheets come through at the same size and place, and the copies in the right order.
- A bug found on the way and fixed in `src/app/save.rs` (`message`): a message could open behind the window it is about, once that window had been clicked after an earlier message. It covers every window that uses these messages. `a_range_and_copies_go_to_the_printer` failed before the fix.
- A private CUPS server for a whole test print was not possible: `cupsd` can only be run by root here.

## Not verified

- Printing on a real printer (forbidden by the task). So `lp` itself was only played by a script; the options are from its manual.
- macOS and Windows.
- The system's own file window (the tests answer it).
- The original's exact look and its preview zoom steps.
- Whether a printer's own margins are larger than a quarter inch.
