# F56: Publish to PDF and Publish to HTML

File > Publish To > PDF and File > Publish To > HTML now work. Rules and decisions are in `research/publishing-pdf-html.md`. The help topic is "A PDF or web pages of your scrapbook".

## What

- File > Publish To > PDF: one PDF page for each scrapbook page, in order, at the page's exact size. Each page is one JPG drawn by the Page renderer, so it looks as it does in the Page editor. Text cannot be selected.
- Print resolution (the page's own, usually 200 per inch, JPEG 95) or Screen resolution (96 per inch, never more than the page has, JPEG 80).
- A page over 200 inches uses the PDF's larger units.
- File > Publish To > HTML: index.html for page 1, then page-2.html and so on, with images/page-1.jpg and so on. Each page has the scrapbook's name, Previous and Next, links to all pages, and its picture. No scripts; the picture shrinks to fit a phone.
- Presets and sizes follow Publish To > Images. HTML defaults to Web/Email, JPEG quality 70, 650 x 650.
- Old web pages from an earlier publish with more pages are not deleted. Nothing links to them.
- Cancel leaves nothing new. All pages are drawn before anything is written.
- The scrapbook itself is not changed. Publishing only makes files.

## Code

- `src/publish/pdf.rs`: the PDF, with pdf-writer 0.16.
- `src/publish/html.rs`: the web pages.
- `src/app/publish_pdf_html.rs`: the two windows and the work's start.
- Hooks in `src/app/file.rs`, `src/app.rs` and `src/app/save.rs`.
- Parts of `src/app/publish_images.rs` and `src/publish/images.rs` opened up for sharing: the field rows, the progress box and starting the thread.
- `Cargo.toml` and `Cargo.lock`: pdf-writer 0.16 (MIT OR Apache-2.0) makes the PDF. lopdf 0.48 (MIT) is for tests only; it reads the PDF back.

## Tests

- 7 tests in `tests/app_publish_pdf_html.rs`, all pass on this machine's graphics. lopdf reads the PDF back; every link and picture of the web pages is followed from index.html.
- One line changed in `tests/app_export_images.rs`.

## Notes

- Checked by hand with pdfinfo and pdftoppm: the PDF has 2 pages, at 4 x 3 inches and 5.5 x 8.5 inches.
- Headless browser shots of the web pages at 390 and 1280 wide. No sideways overflow at either width.
- The pictures from those checks are in `target/tmp/publish-pdf-html`.
- The first edits to existing files (in the source and the tests) were made with a Python script run through the shell, not with the file editing tool. Later edits used the editing tool.
- Known gap, from `research/project-format.md` R19: the original's finished box offers "Open output folder" or "Open PDF file", and records the place in PublishLocations on the next save. openscrap does neither yet, for Images also. F86 is the task for it.

## Not verified

- The system's own file window. The tests answer it in its place.
- Windows and macOS. Only Linux was run.
- The PDF in Acrobat, or printed on a real printer.
- A scrapbook with very many or very large pages. All finished JPGs are held in memory until they are written.
- The original's resolutions and its HTML layout.
