# Printing: File > Print, Print Setup and Print Preview (F57)

Findings and decisions from F57. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md`, sections 2 and 5. Terms are in GLOSSARY.md: Publish, Page renderer, Page model,
Page Settings, Empty photo frame.

Code:

- `src/publish/print.rs`: the paper list, how a page lies on a sheet, and `Sheets` (the laid-out sheets). CUPS
  turns `Sheets` into the PDF, with one sheet for each page. Windows draws them.
- `src/publish/print/system.rs`: the printing system's trait, and CUPS (through its own `lpstat`, `lpoptions` and `lp`).
- `src/publish/print/system/windows_system.rs`: Windows' printing: what is asked of Windows and what is made of its
  answers. It runs on every system.
- `src/publish/print/system/windows_system/calls.rs`: the real Windows functions. Windows only.
- `src/app/print.rs`: the boxes, what is kept, and the start of the work.
- `src/app/print/windows.rs`: Print, Print Setup and Printer Properties.
- `src/app/print/preview.rs`: Print Preview.
- Hooks: `src/app/file.rs` (the three commands), `src/app/window.rs` (picks CUPS or Windows), `src/app.rs` (the field),
  `src/publish.rs` (the module). `src/publish/pdf.rs` now has a shared writer, `bytes`, with `Sheet`, which
  F56's PDF also uses.

## The windows

- File > Print... opens the Print window: group "Printer" (Name, Properties..., Status, Type, Where, Comment,
  Print to file), group "Print range" (All, Pages from/to, Current Page), group "Copies" (Number of copies,
  Collate). OK, Cancel.
- File > Print Setup... opens the Print Setup window: group "Printer" as above, group "Paper" (Size, Source),
  group "Orientation" (Portrait, Landscape), group "Page Scaling" (Shrink large pages, Fit to paper, Scale to
  size with Height and Width). OK, Cancel, Help. Help opens the topic "Printing".
- File > Print Preview opens the preview over the whole window. Buttons: Print..., Next Page, Prev Page, Two
  Page (One Page when two are shown), Zoom In, Zoom Out, Close. The status line says "Page N", or "Pages N-M".
- Printer Properties (from Properties...): Sides, Color, Quality, each with the printer's own setting first.
  OK, Cancel.

## Known from the notes and followed

- The fields, their order and their defaults are from `research/ui-inventory.md`, section 5: Print range All
  first, Copies 1 with Collate, Shrink large pages first, Scale to size in Inches, Source "Automatically
  Select", Orientation Portrait first.
- Pages from and to default to 1 and the page count, as the notes say.
- The preview's buttons and status line are from section 5. The Print button is the first one.
- No Network button in Print Setup, as the notes say.

## Decisions (research was silent)

- Each printed page is one sheet in a PDF, made by the same writer as Publish To > PDF, with one sheet for
  each page, in order.
  - Why: the sheet is drawn by the Page renderer, so it prints as it looks in the Page editor. One writer
    means one set of rules.
- On CUPS, the PDF is sent to `lp` on its input. No file is made on the disk, unless Print to file is ticked.
  - Why: nothing is left behind after printing.
  - Windows does not use a PDF (see "Printing on Windows (F88)").
- The sheets are sent with `print-scaling=none`.
  - Why: the sheets are laid out already. A printer that scaled them again would move them.
- Printing is at the page's own resolution, with JPEG quality 95. This is the same as Publish To > PDF's print
  resolution.
  - Why: a printed page should keep its own detail. The numbers are our decision.
- The sizes offered are the ones openscrap knows that the printer lists (`lpoptions -p <printer> -l`). If the
  printer lists none it knows, all fourteen are offered: Letter, Legal, Executive, Statement, Tabloid, 12 x 12, 13 x 19, 8 x 10, 5 x 7,
  4 x 6, A3, A4, A5 and A6.
  - Why: a printer's own list is the sizes it takes. The fourteen are common ones.
  - Any size the printer names by its inches, such as `3.5x5`, is known too. Envelopes and other named sizes are
    left out. If the printer's default is one of those, Letter is used when the printer has it, else its first size.
- A borderless size is a size whose printer name ends in `.Borderless`. It has no margin.
  - Why: the printer's list says it prints to the edge, so the page needs no margin.
- Until the person picks a paper, the printer's own default paper is used, or its first one. A picked paper is
  kept while the printer takes it. When another printer is chosen and does not take it, the printer's own
  paper is used again.
  - Why: the printer knows what is loaded. A person's pick is kept, but not one the printer cannot use.
- The margin is a quarter inch on every edge. A borderless paper has none.
  - Why: CUPS' real margins are not read, so this is the edge most printers can print inside.
- A page is never turned by itself, and never stretched. It is always centred on the sheet.
  - Why: a page keeps its shape. Only the person's own choice turns the sheet.
- Landscape is a wide sheet: the paper's two sides swap, and the page is laid on it as before.
  - Why: the paper turns, not the page.
- Properties is our own small window, because CUPS has no window for a printer's driver.
  - Why: the three choices (sides, colour, quality) are sent to CUPS as options. Anything else the printer has
    is not offered.
- Source lists the printer's own trays, after "Automatically Select".
  - Why: the printer knows its trays.
- Printers are looked for on a thread each time Print, Print Setup or Print Preview opens. Until the new answer
  comes, the last one is shown.
  - Why: a network printer can take seconds to answer, so the window does not wait for it. A printer switched
    on since the last open is found.
- A new App has no printing system (`NoPrinting`), so it lists no printers and sends nothing. Only the real
  window gets CUPS or Windows (`src/app/window.rs`).
  - Why: a test, which has no window, can never reach a printer.
- Scale to size starts with the current page's size, in the unit the box is in. Height and Width each have a
  unit list: Inches, Centimeters, Millimeters. Changing a unit keeps the same length.
  - Why: the page's own size is the natural start. Two lists let each side be typed in its own unit. The
    notes show two unit drop-downs.
- A Scale to size length must be above 0 and at most 200 inches. Otherwise the window says so and stays open.
  - Why: our limit, so a typing slip cannot ask for a sheet the size of a wall.
- Scale to size may run over the paper's edge.
  - Why: it sets the size the person typed. The margin is only kept by Shrink large pages and Fit to paper.
- Empty photo frames are left out, as when publishing.
  - Why: their grey box and prompt are for the person making the page. This is the same rule as F56.
- Copies is 1 to 999. Collate is only offered for more than one copy, and not for a file.
  - Why: our limit. A file has the pages once, so copies do not apply.
- Copies that are collated are made by the printing system (`lp -n`). Copies that are not collated are put in the PDF
  itself: each page as often as asked before the next one. On both sides of the paper, the two pages of one paper stay
  together, and an odd last page gets an empty back.
  - Why: CUPS's own filter ignored every way to ask for copies that are not collated (`collate=false`,
    `Collate=False` and `multiple-document-handling=separate-documents-uncollated-copies`, tried with `cupsfilter` on
    CUPS 2.4.20). Each picture is in the file once, so the file stays small.
  - Whether the printer's own setting is both sides is read from its `sides` or `Duplex` option.
- Print range Pages must go from 1 to the page count, with the first page first.
  - Why: a clear message is better than a guess.
- Print to file: the file is `<scrapbook> - Print.pdf` in the scrapbook's Published Files folder. The system's
  file window picks it. A name without `.pdf` gets `.pdf` added, and an existing file is asked about first.
  - Why: the same folder as Publish. The file must open as a PDF. The same question as Publish To > Images.
- Preview zoom steps are 1, 1.75, 3 and 5 times the whole sheet. Zoom 1 fits the whole sheet in the window.
  - Why: the steps are our decision. The notes do not give the original's.
- Print... in the preview closes the preview and opens the Print window. Current Page there is the first page the
  preview showed, not the Page editor's.
  - Why: the preview is for looking first. Printing is the next step.
- Escape closes the preview. Page Up and Page Down move between pages.
  - Why: the usual keys for these.
- After printing, a box says the pages were sent to the printer, with its name. For a file it says where the
  file is.
  - Why: the person sees what happened, and where the file went.
- Cancel while the work runs stops it. The `lp` program is stopped too.
  - Why: the person asked to stop. The test `cancel_prints_nothing` checks that nothing is printed.
- What is set in Print or Print Setup, once OK is pressed, is kept until openscrap closes. It is not kept in
  the scrapbook.
  - Why: the same printer and paper are wanted for the next job. A scrapbook is not changed by printing.

## Printing on Windows (F88)

- The sheets' pictures are drawn on the printer through GDI. They are not sent as a PDF.
  - Why: Windows has no program or function that prints a PDF on every printer. The pictures and their places
    are already known.
- Printers are the ones installed and the ones connected to on the network. One that does not answer is still
  listed, with Status "Not available".
  - Why: the person can see it. It may only be slow to answer.
- All papers the printer names are offered, with its own names, if both sides are 1 to 200 inches. Envelopes too.
  - Why: Windows tells each paper's size, so none has to be known by name. `media` is Windows' paper number.
- A paper whose name has "borderless" in it has no margin. Otherwise the margin is a quarter inch, as with CUPS.
  The printer's own unprintable edge is only used to place the page rightly.
  - Why: the name says the printer prints to the edge. The printer's own edge is only needed to place the page.
- If a printer tells no papers, the fourteen known ones are offered (the list in the CUPS decisions above), and
  asked for by size.
  - Why: a printer that tells nothing still gets a paper. Asking by size works without a name.
  - A paper picked on another printer is asked for by size too, when this one does not list its number.
- If the printer's default paper has no size, Letter is used when it has that, else its first paper.
  - Why: the same as with CUPS.
- Source lists the printer's trays, except Windows' own automatic one (number 7).
  - Why: the app has "Automatically Select" already. A picked tray that is gone is an error, not a silent other
    tray.
- Copies that are collated are made by the printer when it says it can make that many and collate. Otherwise
  openscrap sends the sheets again for each copy, on both sides each copy starting on a new paper.
  - Why: the printer does it itself when it can. Otherwise each copy is a full set of its own.
- Quality: Draft, Normal and Best are Windows' draft, medium and high.
  - Why: these are the three steps Windows has.
- Printing starts from the person's own settings for the printer. Only what was asked is changed.
  - Why: the printer stays as the person set it for their own work.
- Cancel between two sheets takes the whole printout back. A Windows file window of a printer that makes files
  ("Microsoft Print to PDF"), cancelled there, counts as Cancel.
  - Why: a printout with sheets missing is wrong, and the person asked to stop.
- Status says the most pressing thing (offline, paused, paper jam, out of paper, ...).
  - Why: one word tells the person what to do. Windows' status bits are read most pressing first.

## Checked by hand

- On this machine, `lpoptions -p <printer> -l` of a real network printer lists sizes such as `4x6.Borderless`
  and `Letter`. openscrap read twelve papers and the default (Letter) from it. The printer's name is not written here.
- With no printer, `cupsfilter` ran CUPS's filters on the printed PDF with openscrap's options. Portrait and landscape
  sheets came out at the same size and place, and pages at their own size stayed at 200 pixels per inch.
- On Windows Server 2025 in the windows-vm, with two temporary printers that use the "Microsoft Print to PDF" driver
  and a file as their port: Letter upright and landscape, two sheets, 2 copies, gave four pages of the right paper
  size. The picture was at the asked place to within 0.01 inch, the right way up, and in the right colours.
  - openscrap itself, there: Print listed the printers and printed its page to one of them. "Microsoft Print to PDF" opened
    Windows' own file window over openscrap, and Escape in it ended the printing.
  - Repeat it: run tests/app_print_windows.rs on Windows with `OPENSCRAP_TEST_PRINTER=<name>` (and
    `OPENSCRAP_TEST_LANDSCAPE=1`). Name only a printer that makes a file.

## Not verified

- Printing on a real printer. This was forbidden by the task; `lp` was not run on a real printer.
- Real printers on Windows. The task forbade them. Not yet checked there: trays, two-sided printing, borderless
  papers, colour and quality, and printer-made copies, on a real driver.
- macOS. Still unrun.
- The system's own file window. The tests answer it in its place.
- The original's exact look, and its preview zoom steps.
- Whether a printer's own margins are larger than a quarter inch.
