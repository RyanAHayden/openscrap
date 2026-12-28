# Publishing pictures: Save As Image, Publish To Images and Save As PNG (F55)

Findings and decisions from F55. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md`, sections 2, 4 and 5. Terms are in GLOSSARY.md: Page model, Page renderer, Project file,
Page Settings, Auto-save, Right-click menu.

Code: `src/publish/images.rs` (drawing and files), `src/publish.rs` (progress and stop), `src/app/publish_images.rs`
(the windows and the work's start).

## The windows

- Page > Save As Image opens a window for the page shown.
- File > Publish To > Images opens a window for every page, in one folder.
- An object's right-click menu > Save As PNG opens the system's file window at once. It has no window of its own.
- The two windows have a group "Image" (output name or folder, Browse..., Preset) and a group "Advanced" (Image
  type, JPEG quality, Width and Height, the Picture size line, and the transparent checkbox for PNG).
- Bottom: OK, Cancel, Help. Help opens the topic "Pictures of your pages".

## Known from the notes and followed

- Save As Image: default name `<Pictures folder>\<project> - <page name>.jpg`. Preset Full Size, JPG, JPEG quality 90.
  Width x Height 0 x 0, greyed unless Custom.
- Publish to Images: default folder under Documents, `Scrapbook MAX! 2.0\Published Files\<project>\Images`.
  Full Size, JPG, JPEG quality 90, 0 x 0 greyed.
- Image type is JPG, PNG or TIF. The file name's ending follows it.
- The checkbox "Make background transparent (save as embellishment)" appears for PNG.
- A 12 inch page at Full Size as PNG is 2400 x 2400 pixels, RGB: one picture pixel per page pixel, 200 per inch.

## Decisions (research was silent)

- Standard is 1024 x 1024 at JPEG quality 80. Web/Email is 650 x 650 at quality 70.
  - Why: the original's Slideshow defaults (1024 x 1024, 80) and its HTML window (650 x 650, 70) give these.
    Its Save As Image window did not show them.
- Full Size uses quality 90, as the original does. Quality can still be changed after a preset.
- Width and Height are the room the page fits in. The page is never distorted.
  - Why: a stretched page looks wrong. A room is what Custom needs.
- An empty or 0 side follows the other side.
  - Why: one side is enough to set the size.
- Both sides empty or 0 is refused, with "Enter a width and a height of 1 to 30000 pixels."
  - Why: with neither side there is no size.
- At most 30000 pixels a side.
  - Why: the same limit as Page Settings.
- Full Size shows 0 x 0, greyed, as the original does. Picking Custom from it fills in the page's own size.
  - For Publish To that is the first page's size. For Save As Image it is the page shown.
  - Why: the page's own size is the natural start. The first page is the simplest one to use.
- Other presets keep their numbers when Custom is picked.
  - Why: a typed size should not be lost on a change of preset.
- The "Picture size" line is not in the original. It says what comes out. If the pages differ in shape, it says each
  page keeps its own shape.
  - Why: the user sees the result before pressing OK.
- JPEG quality is greyed for TIF too, not only for PNG.
  - Why: TIF is not written as JPEG, so the setting would do nothing.
- Pictures are drawn at full page size at least, in square parts of 2048 pixels. Then they are made smaller with a
  smooth filter (Catmull-Rom). A size above full size is drawn larger.
  - Why: thin lines and small pictures stay smooth. A whole page can be bigger than a graphics texture.
- JPG, TIF and PNG without the tick have no alpha. See-through parts of the page are drawn over white.
  - Why: a JPG cannot hold see-through, so a picture looks the same in every viewer.
- TIF is not compressed.
  - Why: the TIFF library's default. openscrap does not choose it.
- Transparent leaves out only the page background. Objects stay.
  - Why: a picture made to lay over other work should keep what is on it.
- An empty photo frame is left out of every picture. Saving one alone as PNG says there is nothing to see in it.
  - Why: its grey box and "Double-click to select a photo" are for the person making the page.
- The app does not close while pictures are being saved. The box stays, with Cancel.
  - Why: closing would cut the pictures off without a word.
- Save As PNG's file window offers PNG only.
- Publish To file names are "<scrapbook> - <page>.<ending>". A page with no name is "Page <number>".
- Characters a file name cannot have (\ / : * ? " < > | and control characters) become _. Spaces and dots at the start
  and end are removed.
  - Why: the names must work on Windows and other systems.
- Pages with the same name, ignoring capitals, get " (2)", " (3)" and so on.
  - Why: equal names would overwrite each other.
- Save As Image and Save As PNG start in the Pictures folder. Publish To uses openscrap's own folder in Documents:
  openscrap, Published Files, the scrapbook's name, then Images.
  - Why: openscrap keeps its own folders. The original's name is not used.
- A copy made by Auto-save takes the scrapbook's own name, without " - auto-save" and its number.
  - Why: the time of the copy should not be in the picture's name.
- The file name's ending and Image type follow each other. A missing ending is added. A name with no folder goes in
  the Pictures folder.
  - Why: the name and the kind must never disagree.
- In Publish To, Image type sets the ending of each file. The folder name is not changed.
  - Why: every picture in the folder is of the kind the user picked.
- openscrap asks before it overwrites a file. It does not ask again when the system's file window already asked.
  - Why: a second question about the same file is a nuisance.
- Save As PNG asks the system's window for the file. It asks its own question only when an ending was added,
  because the system's window did not show that name.
- Save As PNG offers "<scrapbook> - <name>.png" in the Pictures folder. The name is Photo, Embellishment, Paper Scrap,
  Text or Group, by the object selected.
- Save As PNG saves all selected objects together, in one picture at the page's resolution.
  - The picture is as large as their frames, and larger where a shadow or letters go outside.
  - Parts off the page are included.
  - Why: the user wants the objects, with nothing behind them.
- The work runs on a thread of its own, with its own page renderer on the same graphics device. The window keeps
  working meanwhile.
  - Why: a large page can take a while.
- A file is written beside its name first, then renamed over it. It is written whole or not at all.
- Cancel stops the work at its next step. Finished pictures stay.
  - If one or more were saved, openscrap says how many, and where.
  - If none were saved, nothing is said.
- A failure part way: openscrap says how many were saved, and why it stopped. The window comes back, to fix the
  place or the size.
- A failure of one picture: "The picture could not be saved." and the reason. The window comes back.
- No graphics: a message says pictures cannot be made. No window opens.
  - Why: a page cannot be drawn without a graphics device.
- While the work runs, a box shows "Saving page N of M", or "Saving the picture", with a bar and Cancel.

## Once it is published (F86)

Shared by Publish To > Images, PDF and HTML. Each kind has its own boxes, as noted here.

- The "Publish Complete" box has "Open output folder", ticked at first.
- PDF also has "Open PDF file", not ticked at first.
  - Why: our decision. The research says only that the box has it. One thing opens, not two.
- OK (and Enter or Escape) opens what is ticked, in the system's program.
- For PDF, the output folder is the one the file is in.
- What is ticked is remembered until openscrap is closed, as in Export Template's box.
- The place goes in the project file's PublishLocations on the next Save: Images_Folder, PDF_Filename or HTML_OutputFolder.
  - Each kind keeps the others' places.
  - The place is the whole path, with no slash at the end, in the form of the system openscrap runs on.
- The scrapbook then counts as changed, so Save is on and closing asks.
  - Publishing to the place the file already holds is no change. The saved file would be the same, so there is nothing to ask about.
- Undo does not take the place back.
- Not kept, and no tick boxes: Save As Image, Save As PNG, printing to a file (not Publish To), and a publish that was stopped or failed.
- A scrapbook in no file yet keeps the place until its first save.
- Auto-save makes a copy after a publish only if the pages also differ from its last copy, or there is no copy since. So a crash could lose the place, never pages.
- The place is not offered the next time you publish. The window starts at the usual folder.
  - Whether the original offers it is not known.

## The system's file window on Linux (seen in T51)

- GTK, through the desktop portal.
- GTK adds no ending. openscrap does.
- GTK asks before it overwrites the exact name typed. It does not ask when the ending was missing. openscrap does.
- The kind picked in the list is not told to openscrap. rfd 0.18's desktop-portal code reads only the picked file.
  - So on Linux, Save As Image's file window lists one entry: "Pictures (*.jpg, *.png, *.tif)" (B35).
  - The name's ending sets Image type. With no ending, Image type stays as set in the window.
  - Why: a list of three would promise a choice that is lost.
- Windows and macOS keep the three entries, the set kind first. Save As PNG still lists only PNG.

## Not verified

- Whether Standard and Web/Email have these numbers in the original's Save As Image window. The presets are listed
  there, but their numbers were noted only for the Slideshow and HTML windows.
- Whether the original's Save As PNG works in the trial. `research/ui-inventory.md`, section 4, notes that the trial
  says it does not.
- How the original draws see-through parts of a page into a JPG.
