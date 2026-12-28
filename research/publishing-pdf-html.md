# Publishing a PDF and web pages: Publish To PDF and Publish To HTML (F56)

Findings and decisions from F56. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md`, sections 2 and 5. Terms are in GLOSSARY.md: Publish, Page renderer, Page model,
Page Settings, Project file, Empty photo frame.

Code: `src/publish/pdf.rs` (the PDF), `src/publish/html.rs` (the web pages), `src/app/publish_pdf_html.rs` (the
windows and the work's start). Hooks in `src/app/file.rs`, `src/app.rs` and `src/app/save.rs`. Shared with F55:
`src/publish/images.rs` and `src/app/publish_images.rs`, opened up for the field rows, the progress box and the
thread's start.

## The windows

- File > Publish To > PDF opens the Publish to PDF window.
- File > Publish To > HTML opens the Publish to HTML window.
- Both have group "PDF" or "HTML", then OK, Cancel, Help. Help opens the topic "A PDF or web pages of your scrapbook".
- Publish to PDF: Filename with Browse..., and two round buttons, Print resolution (default) and Screen resolution.
- Publish to HTML: group "HTML" with Output folder and Browse..., and Preset. Group "Advanced" has JPEG quality
  (70), and Width x Height (650 x 650), greyed unless Preset is Custom. A Picture size line is under them.
- Preset lists Full Size, Standard, Web/Email and Custom, as Publish To > Images does. Web/Email is the default.

## Known from the notes and followed

- Publish to PDF: default file is `Documents/openscrap/Published Files/<scrapbook>/<scrapbook>.pdf`.
  Fields, order and defaults are from `research/ui-inventory.md`, section 5.
- Publish to HTML: default folder is `Published Files/<scrapbook>/HTML`, the same as in section 5.
- Web/Email is 650 x 650 at JPEG quality 70, as in section 5 and as `research/publishing-images.md` records.
- Size rules are the same as Publish To > Images (`research/publishing-images.md`).

## Decisions (research was silent)

- A PDF has one page for each scrapbook page, in order. Each page is its exact size in inches.
  - Why: the page should print at the size it was made.
- Each PDF page is one JPG over the whole page. The Page renderer draws it.
  - Why: masks, shadows, frames and effects look exactly as in the Page editor.
  - Cost: text in the PDF cannot be selected or searched.
  - This differs from `research/gui-stack.md`, which recommends krilla for a PDF with real text. That needs a second
    drawing of every effect, mask, frame and bent text, which could then look different from the page.
- Print resolution is the page's own resolution, usually 200 per inch. JPEG quality is 95.
  - Why: the page keeps its own detail. The numbers are our decision; the notes only name the two choices.
- Screen resolution is 96 per inch, never more than the page has. JPEG quality is 80.
  - Why: a screen shows about 96 dots per inch. A picture larger than the page's own would add nothing.
- A page over 200 inches uses the PDF's larger units (UserUnit).
  - Why: a PDF page is at most 14400 units, and 14400 units at 72 per inch is 200 inches.
- The scrapbook's name is the PDF's title.
  - Why: a viewer shows the title in its window bar.
- A name without `.pdf` gets `.pdf` added. Any other ending stays in the name, so `Trip.jpg` becomes `Trip.jpg.pdf`.
  - Why: the file must open as a PDF, and the person's own name is kept.
- A name with no folder goes in the scrapbook's Published Files folder.
  - Why: the same rule as Publish To > Images.
- Web pages: `index.html` is page 1. Then `page-2.html`, `page-3.html` and so on. Pictures are `images/page-1.jpg`
  and so on.
  - Why: plain names work on any web server, whatever the pages are called. Links cannot break on a name.
- Each web page has the scrapbook's name, Previous and Next, a link to every page by name, and its picture.
  - Why: a reader can move about the scrapbook from any page. The layout is our decision.
- A one-page scrapbook has no links.
  - Why: there is nowhere to go.
- Each web page has its style inside it. There are no scripts. The picture shrinks to fit the screen, so it works
  on a phone.
  - Why: the pages work offline, with no other files to fetch.
- Names in the pages are escaped.
  - Why: a page name with `<` or `&` must not break the HTML.
- openscrap asks before it replaces files. For web pages it says how many of the files are there.
  - It does not ask again about a PDF file that was picked with Browse: the system's file window already asked.
  - Why: the same as Publish To > Images. One question is enough.
- Web pages left from an earlier publish with more pages are not deleted. Nothing links to them.
  - Why: openscrap does not delete files it did not just write.
- All pages are drawn before anything is written.
  - Why: Cancel then leaves nothing new and changes no old file. A PDF is written whole or not at all.
  - Web pages are written one file at a time. If the disk fills up part way, some files are new and some are not.
- A failure is said, and the window comes back, so the place or size can be fixed.
- While it works, a box shows "Saving page N of M" with Cancel. The app does not close meanwhile.
  - Why: the same as Publish To > Images. Closing would cut the work off without a word.
- Empty photo frames are left out, as in Publish To > Images.
  - Why: their grey box and prompt are for the person making the page.
- With no graphics, openscrap says so and no window opens.
  - Why: a page cannot be drawn without a graphics device.
- The Picture size line says what comes out, before OK is pressed. The line is ours; the original's window has none.
  - Why: the person sees the result before pressing OK.

## Known gap, not fixed in F56

- The original's box, once finished, offers "Open output folder" for HTML and "Open PDF file" for PDF. It also
  records the place in PublishLocations on the next save (`research/project-format.md`, R19).
- openscrap does neither yet. Images has the same gap (F55).
- F86 is the task for it.

## Checked by hand

- Two-page PDF: `pdfinfo` and `pdftoppm` agree on 2 pages, at 4 x 3 inches and 5.5 x 8.5 inches.
- Web pages: a headless browser shot at 390 and 1280 pixels wide. No sideways overflow at either width.
- Pictures from those checks are in `target/tmp/publish-pdf-html`, which is git-ignored.

## Not verified

- The system's own file window. The tests answer it in its place.
- Windows and macOS. Only Linux was run.
- The PDF in Acrobat, or printed on a real printer.
- A scrapbook with very many or very large pages. All finished JPGs are held in memory until they are written.
- The original's resolutions and its HTML layout.
