# Adding pictures: Photo, Embellishment, Paper Scrap and drops (F42)

Findings from F42. The original is 2.0.7 under Wine. Everything here is measured unless a line says otherwise.
Terms are in GLOSSARY.md: Picture picker, Drag and Drop Assistant, Empty photo frame, Page model, Project file.

## The menu items and the Picture picker

- Object > Photo, Embellishment and Paper Scrap (Ctrl+1, Ctrl+2, Ctrl+3) open a Select window first.
- Titles: "Select Photo", "Select Embellishment", "Select Paper Scrap". Plain Windows style, not the artwork frame.
- Embellishment and Paper Scrap, about 776 x 508 px:
  - "Category" list on the left: one thumbnail per set (the set's `_sbmax.jpg`, 96 px), its name below. Rows 128 px apart.
  - "Files" grid on the right: 96 px thumbnails, cells 139 x 139 px apart, 4 across. Names without the extension.
  - "Browse..." bottom left. OK, Cancel and Help bottom right.
- The first category is picked. No file is picked.
- OK with no file: "Please select a file.", then the window stays.
- Files sort by plain name, so 01, 010, 011, ... 02.
- Browse... replaces the window with the file picker, under the same title. Cancel there cancels the whole add.
- Photo goes straight to the file picker.

## The file picker

- About 720 x 522 px, plain Windows style.
- "Look in:" list, Back, Up, and Views (Thumbnails, Large Icons, Small Icons, List, Details).
- Shortcuts on the left: My Pictures, Gallery (the gallery's Photos folder), My Documents, My Computer.
- My Pictures falls back to My Documents when the folder is missing.
- Folders are listed first, then files with a picture extension. Other files are hidden.
- Extensions listed: png, jpg, gif, bmp, tif.
- It opens in the last folder used.
- A BMP with a version 5 header was refused. A version 3 BMP worked.

## After choosing

- The original then opens the new object's Properties window. Its OK adds the item.
- openscrap opens the same Properties window first. OK adds the item; Cancel adds nothing. See `research/picture-properties.md`.

## Where the new item goes and how big it is (menu)

- Top-left at 0, 0. The new item is selected.
- One picture pixel is one page pixel. The picture's own dpi is ignored.
- Photo: made smaller, never bigger, to fit half the page width x half the page height.
- Embellishment: made smaller to fit the whole page.
- Paper Scrap: always scaled up or down to fit half the page.

Measured (kind, picture, page, result):

| Kind | Picture | Page | Result |
| --- | --- | --- | --- |
| Photo | 300 x 200 | 1600 x 1600 | 300 x 200 (stays) |
| Photo | 60 x 40 | 1600 x 1600 | 60 x 40 (stays) |
| Photo | 4000 x 3000 | 1600 x 1600 | 800 x 600 |
| Photo | 1000 x 3000 | 600 x 1500 | 250 x 750 |
| Photo | 1500 x 1000 | 2400 x 2400 | 1200 x 800 |
| Embellishment | 1500 x 1000 | 1600 x 1600 | 1500 x 1000 (stays) |
| Embellishment | 4000 x 3000 | 1600 x 1600 | 1600 x 1200 |
| Embellishment | 1000 x 3000 | 1600 x 1600 | 533 x 1600 |
| Paper Scrap | 100 x 100 | 1600 x 1600 | 800 x 800 |
| Paper Scrap | 100 x 100 | 600 x 1500 | 300 x 300 |

- Quirk: a Paper Scrap enlarged from the menu gets the aspect (w + 1) / (h + 1). A 300 x 200 picture became
  300 x 200.33 on a 600 px wide page.
- A Paper Scrap dropped on the page keeps its exact aspect.

## Double-click an empty photo frame

- Double-click an Empty photo frame: the Select Photo window opens, then "Adjust to Fit".
- The Select Photo window opens on the second press, not when the button is let go (B87a). See research/opening.md.
- Adjust to Fit text: "In order to make this image look perfect, it must be "cropped" to fit the selected object.
  Please select the area that you'd like to use."
- The crop is centred, in the shape of the frame.
- Saved result, for a 300 x 200 photo in a square frame:
  - File is set. SourceWidth and SourceHeight are set.
  - Crop scale is 0.6667. Crop tx is 50.
  - Place, shape and everything else are unchanged.
- Double-click on a filled photo opens Photo Properties.

## Dropping a picture file on the page

- A "Drag and Drop Assistant" window opens. Its parts:
  - A preview on a checkerboard.
  - Group "Add Image to Scrapbook As": Photo (the default), Embellishment, Paper Scrap, Background, Background (tile).
  - Checkbox "Don't ask me this anymore".
  - OK, Cancel, Help.
- No Properties window follows.
- The new item's top-left lands at the pointer.
- Size rules are the menu's, with one step more: a picture over 1024 px on a side is first taken as 1024 px.
- A drop on an Empty photo frame does not fill it. It adds a new item.
- Several files: asked one by one. Cancel skips only the file being asked about.
- Background saves ShowImage="1" and TileImage="0". Tile saves TileImage="1".
- Every dropped item is named "PhotoN", whatever it is.

## Files copied into the scrapbook

- The picture is copied to the project's Resources\AutoPlay\Images folder. The project file format is in
  research/project-format.md.
- A name already taken gets _1, _2 and so on.
- Identical content reuses the file that is already there.

## Where openscrap differs, on purpose

- The Properties window follows the picker as in the original, with its own differences. See `research/picture-properties.md`.
- Fills an Empty photo frame through Adjust to Fit (F70). The original's behaviour there is in the notes above.
  - Adjust to Fit shows the whole photo with a box on it, which keeps the frame's shape. The box starts in the middle, as large as fits.
  - The box is moved and resized as in Photo Properties: drag inside to move, a handle to resize, Ctrl+drag from anywhere, Ctrl+wheel to zoom. The crop is shared with Photo Properties.
  - OK (or Enter) puts the photo in the frame. One Undo takes it back.
  - Cancel (or Escape) closes the window and leaves the frame empty. Nothing is copied into the scrapbook.
  - The preview shows the frame's own flips and colour changes, as the page will.
  - If the file is gone at OK, a notice says so and the window stays.
  - A large photo is read beside the window. Checkers show until it is ready. A broken file is told a moment later, over Select Photo, which is back as it was.
  - OK uses the photo that was read for the window; it is not read again. If it is still being read, the window waits as it was at OK, and can be cancelled. If the file has changed since, it is read again, beside the window (B50).
  - A picture file the scrapbook may have already (same name and length) is compared with that one beside the window when it is over 1 MB; the window waits meanwhile and can be cancelled (B62).
  - A picture file over 1 MB that the scrapbook does not have is copied beside the window at OK; the window waits meanwhile and can be cancelled, which leaves nothing. When it cannot be copied, a notice says why and OK tries again (B68).
  - When Properties gives a picture a new file and a new shape at the same OK, and both files are over 1 MB and have the same length, those two are compared with each other beside the window too, before either goes to the page; the same file, or two with the same name and contents, is in the scrapbook once (B69).
  - Decisions where research was silent: Cancel closes everything, not back to Select Photo. The window also opens when the photo already has the frame's shape. No Help button, as in the Picture picker.
- Paper Scraps keep their exact aspect, from the menu too.
- Dropped items keep their own kind's name, not "PhotoN".
- No Help button and no Views buttons in the picker.
- My Computer shows Home, File System and the mounted drives off Windows.
- The install search is gone (C6a). Embellishment and Paper Scrap show the sets of the built-in and the user's own galleries, and go straight to the file picker when there are none of their kind.
- The Gallery shortcut (F71) shows two folders, Built-in Gallery and My Gallery (the user's own), and then the
  folders and pictures in the Photos folder of each. With only one gallery there it opens that one's Photos folder, else the
  gallery itself.
- Look in shows a gallery by its name, not its folder's (B27). With both galleries there, Up One Level from one goes to
  the view of both, however it was reached. With only one it goes to the folder on disk.
- "Don't ask me this anymore" is kept in the settings file, so it lasts across starts. Edit > Preferences,
  Environment, has it as "Automatically create object (don't ask)" to untick.
- A large dropped picture is read beside the window. At OK the Assistant waits as it was until it is read, and Cancel skips it (B64).
- With no question, "Processing image..." with Cancel shows while a large one is read. Files are added in the order dropped, and files dropped meanwhile come after them (B64).
- A new project that is not saved yet copies its pictures when it is saved.
- Characters that a project file or Windows cannot have in a name become _.
- Non-picture files dropped together with pictures are passed over silently. Dropped alone, they give a notice.
  What the original does there is not known.
- Select Embellishment has a second tab, Clipart Search: free clipart found on the internet. See `research/online-search.md`.
- Select Photo, also for an empty photo frame, has a second tab, Stock Photos: free photos found on the internet. See `research/online-search.md`.

## How drops reach openscrap

- On X11 winit tells of the files, but not where (read from its code): src/app/drop.rs takes the pointer's next move, or its last known place.
- On Windows src/app/drop/windows.rs is a drop target of our own, in place of winit's. It takes the exact drop point from Windows (B24). It also asks Windows for the front (B25).
- On macOS winit tells of the files. src/app/drop/macos.rs asks macOS where the pointer is at that moment (type-checked only, not run on a Mac).
- On Wayland winit reports nothing. src/app/drop/wayland.rs listens itself on the window's connection.
- Live test on Wayland: headless sway with its own runtime folder, a GTK window as the drag source, and a virtual
  pointer (wlr-virtual-pointer).
  - sway's headless seat has no pointer until such a device exists. `swaymsg seat ... cursor` alone starts no drag.
  - openscrap needs a GPU renderer there.
- Live test on X11: Xwayland as a window inside that sway, the same drag source with GDK_BACKEND=x11, and xdotool.

## Drops on macOS [read T47, not run]

- winit 0.30.13 gives the dropped file's path on macOS, but no position.
- No pointer moves come with the drag itself, so the app cannot learn the place from the drop.
- So the app must ask macOS where the pointer is when the files arrive. B24 does this.
- Not run on a Mac. The check is in journal/2026-12-27-T47-drop-on-a-mac/README.md.

## Drops on Windows [seen T42]

Measured on Windows Server 2025 (build 26100), with a real Explorer window beside openscrap and a simulated mouse.
The page was 1600 x 1600, shown at 36%. The build was unchanged, the debug build. It had no graphics card (B19),
so it drew on Mesa's software Vulkan driver (lavapipe). Results:

- One png, mouse still after letting go: the Drag and Drop Assistant opened with a preview. OK added Photo at 579,488, exactly the drop point. Also exact with no rest before letting go (303,1315).
- Drop on the grey Stage beside the page: added there, at -166,764, exactly the drop point.
- Mouse moving on right after letting go: 40 px and 92 screen px off (landed 1034,957 for 1131,902; and 965,405 for 1131,212). Filed as B24, and B24 fixed it: three such drops then landed exactly.
- png, jpg and txt together: asked for the png, then the jpg. The txt was passed over silently. Embellishment and Background (tile) were chosen, and both came out right.
- txt alone: Notice "notes.txt" is not a picture that can be put on the page.
- After a drop the keyboard stays with Explorer: Enter opened notes.txt in Notepad. Mouse answers work. Filed as B25. B25 fixed it: openscrap asks for the front when files are dropped, and Enter, Escape and the arrows then answered.
- Save wrote all six items and the tiled background. One copy each of a-red.png and b-blue.jpg went to Resources\AutoPlay\Images.

Setup for later Windows checks:

- Put vulkan-1.dll (LunarG runtime 1.4.370.0), vulkan_lvp.dll, lvp_icd.x86_64.json and dxil.dll (Mesa 26.3.3 msvc) beside the exe. Set WGPU_BACKEND=vulkan.
- The Vulkan loader ignored VK_DRIVER_FILES there, probably because everything ran elevated. The driver was registered in HKLM\SOFTWARE\Khronos\Vulkan\Drivers instead: value name is the json's path, DWORD 0.
- UAC was off, so Explorer and openscrap had the same rights. Windows blocks drops from Explorer onto a program run as administrator (general knowledge, not tried).
- ui.py's `place openscrap` can take the app's console window, whose title has "openscrap" too. Click the title bars of Explorer and openscrap to bring them to the front.

Not verified on Windows: Background (stretched), Paper Scrap and "Don't ask me this anymore" (same code as the tests cover); a real graphics card; a Windows 10 or 11 desktop; a physical mouse; a screen scale other than 100%; two screens. macOS was not run.
