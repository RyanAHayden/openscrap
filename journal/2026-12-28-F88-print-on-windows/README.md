# F88: printing on Windows

openscrap now lists Windows printers and draws the pages on the one picked, through Windows' own printing. It was checked by hand on Windows Server 2025 with two file printers. Real printers were not tried.

## What I did

- Added Windows' printing next to CUPS:
  - `src/publish/print/system/windows_system.rs`: what is asked of Windows, and what is made of its answers. Runs on every system.
  - `src/publish/print/system/windows_system/calls.rs`: the real Windows functions. Windows only.
  - `src/app/window.rs` picks CUPS or Windows.
- Made `Sheets` in `src/publish/print.rs`: the laid-out sheets. CUPS turns them into the PDF. Windows draws them.
- Wrote the decisions in `research/printing.md` under "Printing on Windows (F88)". Updated its Code list, Checked by hand and Not verified.
- Added Windows' printing to the Printing system entry in `GLOSSARY.md`.

- In the windows-vm, ran the debug build with the DXC files beside it, so that pages are drawn:
  - Print listed the three printers, the default one first picked, with Status, Type, Where and Comment.
  - OK printed the page to a temporary file printer: one Letter sheet, the page in the middle, as on the screen.
  - On "Microsoft Print to PDF", Windows' own "Save Print Output As" window opened over openscrap. Escape there ended the printing without a message.
- Driver: B20's `ui.py`, changed as T48 says, in `C:\t88`. Not copied here.

## What failed or misled

- The first time, "Save Print Output As" was not on the screen yet after 10 seconds. After that it came within 33 seconds or less; it was not timed. openscrap shows "Printing the page" meanwhile.
- Some of the driver's papers have a space before their name (" 10x15in"). The names are trimmed now. That was changed after the VM runs, and is only type-checked for Windows.

- `src/publish/print/system.rs`'s send took PDF bytes. Windows would have to read a PDF back to draw it. So send now takes `Sheets`, and CUPS makes the PDF itself.
- That change touched `src/publish/pdf.rs`, `src/publish/print.rs`, `src/app/print.rs` and `tests/app_print.rs`. These are outside the task's file list.

- The review found that a paper picked on one printer could be sent by its number to another that lists no papers. It is asked for by its size now. A default paper without a size now gives Letter. Both came after the VM runs and are tested with the stand-in.

## VM state

- windows-vm was stopped when this began (it had been up shortly before), and is stopped again.
- Removed: the two temporary printers and their ports, the scheduled task, `C:\t88`.
- For the check the default printer was set to a temporary one, by turning off "Let Windows manage my default printer". Both were set without noting what they were. The default is now "Microsoft Print to PDF", the only printer there, and the setting is back at Windows' own (its registry value removed).
- An openscrap `content` folder in AppData\Local was there before, and was left.

## Not verified

- Cancel between two sheets on Windows itself: only with the stand-in.
- The Print Setup window's list of papers on Windows: only read through the test, not looked at.
- Real printers on Windows. The task forbade them. Not yet checked: trays, two-sided printing, borderless papers, colour and quality, and printer-made copies, on a real driver.
- macOS. Still unrun.
