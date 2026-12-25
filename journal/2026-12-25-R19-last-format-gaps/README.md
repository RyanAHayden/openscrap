# R19: last format gaps (publish locations, crop, size presets, Preadjust)

R19 drove the original again to close the gaps listed under "Open questions: status after R13" in `research/project-format.md`. The results are in the "R19 findings" section there. Each fact is from one sample.

## What I did
- Ran the original (2.0.7.0 under Wine) in a private copy of the Wine prefix, `context/wine-r19`, so the shared prefix was not touched.
- Ran it under Xwayland on display `:72`.
- Used a small python-xlib helper to send keys and clicks. It lives outside the repo, and is not committed.
- Project: a copy of R15's output, "Copy of My Scrapbook" (3 pages, 6 photos on page 1), saved as `r19-work`.
- Published to Images and to PDF (`pub-1.sbm`, `pub-2.sbm`).
- Cropped a photo at the top and at the left (`crop-top.sbm`, `crop-left.sbm`).
- Changed a page to Pixels/cm (`pxcm.sbm`), and read the 13 presets from `Data/_page_size.xml`.
- Looked for a Preadjust zoom or offset control, and checked the Preadjust elements of the saved dumps from R2 to R19.
- Nested groups were not re-run (answered by R18 and F14).

## New input facts
- The Ctrl key name for the helper must be `Control_L`. `ctrl` failed with a BadRRMode error in python-xlib.
- Page > Settings > Size tab was found at the dialog position seen in this run.
- The publish completion box has "Open output folder" checked by default. It must be unchecked.
- The Tab key (Next Object Below) switches the selection between stacked photos.

## What failed
- Dragging the top handle on the page squashed the photo instead of cropping it. Ctrl+Z restored it.
- Ctrl+S before closing the completion box did nothing.

## Side effects
- A private prefix copy, `context/wine-r19` (git-ignored), deleted at the end.
- Dumps in `context/dumps/r19/` (git-ignored).
- The project copy of R15's output was saved in the real home Documents, and deleted afterwards with its `Published Files` folder.
- Stopped my wineserver on my prefix with `wineserver -k`, and my Xwayland by its pid.

## Follow-up
- None filed. The items still open are listed under "Not verified".

## Not verified
- Slideshow, Screensaver, HTML, Movie, Photo CD and Slideshow CD publish were not run. They needed extra dialogs or media, and Movie and Screensaver likely need codecs or installers under Wine.
- Right-edge and bottom-edge crops were not run.
- Why R15's object size (456.73 x 365.39) differed from this run's (640 x 512) is not known.
- The Preadjust zoom and offset UI was not found. It could be in a place not opened: the Paper scrap and Embellishment dialogs, the pattern fill dialog, and the page background image dialog.
- Presets other than 8 x 8 were not picked in the UI one by one; they were read from `_page_size.xml`.
- The Size unit change with Yes to relayout was not run.
- Each fact is one sample.
- The saved files were not reopened in the app after saving.
