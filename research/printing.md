# Printing: File > Print, Print Setup and Print Preview (F57)

Findings and decisions from F57. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md`, sections 2 and 5. Terms are in GLOSSARY.md: Publish, Page renderer, Page model,
Page Settings, Empty photo frame.

Code:

- `src/publish/print.rs`: the paper list, how a page lies on a sheet, and the PDF with one sheet for each page.
- `src/publish/print/system.rs`: the printing system (CUPS, through its own `lpstat`, `lpoptions` and `lp`).
- `src/app/print.rs`: the boxes, what is kept, and the start of the work.
- `src/app/print/windows.rs`: Print, Print Setup and Printer Properties.
- `src/app/print/preview.rs`: Print Preview.
- Hooks: `src/app/file.rs` (the three commands), `src/app/window.rs` (CUPS), `src/app.rs` (the field),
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
- The PDF is sent to `lp` on its input. No file is made on the disk, unless Print to file is ticked.
  - Why: nothing is left behind after printing.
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
  window gets CUPS (`src/app/window.rs`).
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

## Known gap

- Windows has no `lp` and no CUPS. No printers are listed there, and the Print window says that no printing
  system was found. Print to file and Publish To > PDF still work.
  - Why: no Windows printing system is built. Only CUPS is.

## Checked by hand

- On this machine, `lpoptions -p <printer> -l` of a real network printer lists sizes such as `4x6.Borderless`
  and `Letter`. openscrap read twelve papers and the default (Letter) from it. The printer's name is not written here.
- With no printer, `cupsfilter` ran CUPS's filters on the printed PDF with openscrap's options. Portrait and landscape
  sheets came out at the same size and place, and pages at their own size stayed at 200 pixels per inch.

## Not verified

- Printing on a real printer. This was forbidden by the task; `lp` was not run on a real printer.
- macOS and Windows. Only Linux was run.
- The system's own file window. The tests answer it in its place.
- The original's exact look, and its preview zoom steps.
- Whether a printer's own margins are larger than a quarter inch.
