# openscrap Help

The app shows this text in Help > openscrap Help (F1). Each heading is a topic. After these topics the app lists every menu's commands, taken from the command table, so they are not repeated here.

## Getting started

openscrap is an open-source app for making digital scrapbook pages.

openscrap opens on the welcome screen. It asks what you want to do: make a new scrapbook, or open a saved one.

To make a scrapbook, press Create a New Scrapbook. The steps are in "New scrapbook" below.

Add text to a page from the Object menu or the toolbar: Caption (Ctrl+4), Ribbon Text (Ctrl+5) or Journal Text (Ctrl+6). Each opens its Properties window first. OK puts the text on the page. Then drag it where you want it. See "Text Properties" below.

File > Save keeps your scrapbook in a project file: see "Saving your scrapbook" below.

openscrap comes with its own embellishments, fonts, papers and starter themes. You can add your own in the openscrap folder of your Documents folder: pictures in Gallery, templates in Templates and fonts in Fonts.

## New scrapbook

The New window is Create New Scrapbook. It opens from the welcome screen, or from File > New (Ctrl+N).

- Pick a theme in the list, type a name in the box, then press OK.
- A theme is a ready-made set of pages with pictures and fonts.
- Blank Scrapbook is one empty page. At first it is 4K - Wide: 3840 by 2160 pixels, at 400 pixels per inch. Edit > Preferences, Blank Project Defaults, changes its size.
- Double-click a theme to make it at once.
- The name cannot be empty, and cannot hold the characters listed in "Saving your scrapbook".
- If the name is taken, openscrap asks before it replaces that scrapbook. If you say Yes, the old scrapbook's whole folder goes to the trash as "<name> (replaced)", so you can get it back.
- Right-click one of your own themes to rename or delete it. Both change its file in openscrap, Templates, in your Documents folder.
- Rename gives the theme another name. Two themes cannot have the same name, whatever the capitals.
- Delete sends the theme's file to the trash, after a question.
- Built-in themes, and Blank Scrapbook, cannot be renamed or deleted.

## The app window

- At the top is the menu bar. At first it has eight menus: File, Edit, Align, Page, Object, Effects, View and Help.
- Under it are the toolbars.
- The rest is the page editor: your page on a grey stage.
- When a project file is open, a row of page tabs above the page shows its pages.

## Dark Mode

Dark Mode is an extra. It is off until you turn it on. While it is off, View has no Dark Mode row.

- To turn it on, add the line extras = dark-mode to the settings file, then restart openscrap. The settings file is ~/.config/openscrap/settings on Linux and Mac, and %APPDATA%\openscrap\settings on Windows.
- Then choose View > Dark Mode. It makes the windows, menus and toolbars dark. Choose it again for light.
- The choice is kept for the next start.
- Your page, saved files, exports and prints do not change. Print Preview's sheet stays white.
- The stage color you picked in Preferences is used in both looks.

## Toolbars

There are three toolbars: Standard, Common and Align. Standard and Common are shown at the start.

- Rest the pointer on a button to see what it does.
- To show or hide a toolbar, use View > Toolbars, or right-click a toolbar.
- The Publish button (F7) opens the same list as File > Publish To.
- The Help button opens this window.
- Each toolbar has a small arrow at its end. Its tooltip is Add or Remove Buttons.
- Add or Remove Buttons first lists the buttons that do not fit in a narrow window.
- Then it lists each toolbar's buttons, with a tick, an icon and the shortcut. Click a button to show it or hide it.
- The list stays open after a click.
- Reset Toolbar at the end of a toolbar's list puts a built-in toolbar back as it was. It asks no question.
- Customize... opens the Customize window, at the end of a toolbar's list or in its right-click menu. See "Customize window".
- Your own toolbars are listed in View > Toolbars and in a toolbar's right-click menu.

## Customize window

The Customize window changes the toolbars, the menus and the shortcuts. It opens from Customize... at the end of a toolbar's list, or in a toolbar's right-click menu.

- The window has the tabs Toolbars, Commands, Keyboard and Options, and a Close button.
- Changes take effect at once. There is no Cancel. Escape closes the window.
- Everything you change in the Customize window is kept for the next start.
- If the settings file cannot be written, a message says so, and the changes last for this run only.
- While the Customize window is open, the toolbar buttons and the menu items do not run their commands. The page still takes the mouse.
- On the Toolbars tab, New... makes your own toolbar. You can have up to 10.
- A toolbar's name can be up to 40 characters. Two toolbars cannot have the same name, whatever the capitals.
- A name cannot hold =, # or a comma.
- Rename... and Delete work on your own toolbars. Delete asks first.
- Reset... on the Toolbars tab puts a built-in toolbar, or the menu bar, back as it was. It asks first.
- Menu Bar is always ticked, and it cannot be hidden.
- On the Commands tab, pick a category and drag a command onto any toolbar or into a menu. A black mark shows where it goes.
- A command is on a toolbar once. Dropping it there again moves it.
- Drag a button along its toolbar, or to another toolbar, to move it.
- Drag a button off its toolbar to remove it. On a built-in toolbar it is only hidden, and Add or Remove Buttons brings it back.
- On the Keyboard tab, pick a command, press the new keys, then press Assign. Remove takes a shortcut away.
- A command can have several shortcuts. The first one is shown in menus and help.
- Reset All on the Keyboard tab puts all the shortcuts back. It asks first.
- Plain or Shift arrow keys, Escape, Enter and Space cannot be a shortcut. Tab can.
- Escape leaves the shortcut box without changing anything.
- On the Options tab, Large icons shows bigger toolbar icons: 32 points instead of 24. It is off at first.
- Show ScreenTips on toolbars shows the tip when you rest the pointer on a button. It is on at first.
- Show shortcut keys in ScreenTips adds a button's shortcut to its tip. It is off at first.

## Changing the menus

You can change the menu bar in the Customize window. Changes are kept for the next start.

- To make a menu, pick the Commands tab and the category New Menu. Drag New Menu to the menu bar, or into a menu.
- A box asks for the menu's name. Cancel makes nothing.
- A name can be up to 40 characters. Two menus cannot have the same name, whatever the capitals.
- A name cannot hold =, #, a comma or a control character.
- While the Customize window is open, a click on a menu's title opens that menu, and it stays open. Nothing in the menus runs.
- Drag a command into a menu, along a menu, or onto a toolbar to move it. Drag it from the Commands tab to add it.
- Drop a command on a menu's title to put it at the end of that menu.
- The menu bar holds only menus. A command dropped on its empty part changes nothing.
- Drag a menu along the menu bar, into another menu, or off the bar. A menu dropped into itself changes nothing.
- The recent projects list in File and Your own toolbars in View > Toolbars cannot be moved. They show as grey rows.
- Right-click one of your own menus to rename it or delete it. Delete asks first. The menus inside it go too.
- Your own menus cannot go on a toolbar. Dropping one there asks whether you want to delete it.
- The Built-in Menus category brings back a built-in menu, as you had changed it.
- A command taken off every menu still works from its shortcut and its toolbar button.
- View > Reset Menu (Ctrl+Alt+R) puts the menu bar and all menus back. It asks first, because your own menus are deleted.
- Reset Menu is greyed until you change something. On the Toolbars tab, Reset... with Menu Bar picked does the same.

## The page editor

- Click an item to select it. It gets an outline with eight round handles.
- Click an empty part of the page to select nothing.
- Drag an item to move it.
- Drag a handle, or a side of the outline, to resize the item.
- Drag just outside a corner, or just outside a side's middle handle, to turn the item. The pointer is a curved arrow there.
- Hold Shift while you drag a handle to switch between keeping the item's proportions and not.
- To line up two or more items, click one, then Shift+click the others.
- The last item you select is the one the others line up with.
- Then pick a command from the Align menu.
- Align > To Page lines the items up with the page instead. Then one item is enough.
- Edit > Undo (Ctrl+Z) takes back the last change, and Edit > Redo (Ctrl+Y) puts it back.
- The Edit menu names the step, such as Undo object move. With nothing to undo, it says just Undo.
- Cut (Ctrl+X) takes the selected items off the page and keeps them for Paste.
- Copy (Ctrl+C) keeps a copy of the selected items for Paste.
- Paste (Ctrl+V) puts the copied items on the page, on top. It also works on another page.
- Paste also works in another scrapbook, and in another openscrap window.
- Pictures come along. They are copied into that scrapbook.
- Delete (Del) removes the selected items.
- The arrow keys move the selected items a tiny step. Hold Shift for a bigger step.
- Edit > Arrange puts an item over or under the others.
- Hold Shift while you drag an item to keep the move straight.
- Edit > Group (Ctrl+G) joins the selected items into one group. A group moves, resizes and turns as one.
- Edit > Ungroup (Ctrl+Shift+G) takes a selected group apart. Its items are selected afterwards.
- Edit > Lock (Ctrl+L) locks the selected items. A click goes through a locked item to what is under it.
- Edit > Unlock All (Ctrl+Shift+L) unlocks every locked item.
- Edit > Pin (Ctrl+P) pins the selected items. A pinned item can be selected but not moved, resized or turned.
- Edit > Unpin (Ctrl+Shift+P) unpins the selected items.
- Click a Ribbon Text, or a caption that is Bendable, to select it. Round dots show on its bending line instead of a box. Hold Shift to show the box and handles instead.
- Drag a dot to bend the text. On a caption, dragging an end dot also moves the frame. A middle dot leaves the frame.
- Drag a caption's top or bottom line, between its dots, to move that whole line.
- Drag a Ribbon Text's curve to move the text.
- Right-click on the line, between two dots, to add a dot there. The text must be selected first. Right-click a dot or the words to open the menu. A dot can only be taken away with Undo.
- Tick Bendable in a caption's right-click menu, or in Text Properties, to bend it. A Ribbon Text always bends.

## Adding pictures

- Object > Photo (Ctrl+1) adds a photo to the page. Embellishment (Ctrl+2) and Paper Scrap (Ctrl+3) add the other two kinds. The Common toolbar has a button for each.
- A window opens with the categories on the left and the files on the right. Pick a category, then a file, then press OK. OK with no file picked asks you to pick one.
- Browse... opens the file picker, so you can pick a picture from your own folders.
- Photo opens the file picker straight away.
- The file picker has shortcuts on the left: My Pictures, Gallery (the Photos folder of the galleries), My Documents and My Computer.
- The file picker shows picture files: png, jpg, gif, bmp and tif.
- After you pick a picture, its Properties window opens. OK puts the picture on the page, and Cancel adds nothing.
- Clipart Search and Stock Photos work the same way. Filling an empty photo frame does not open this window. It opens Adjust to Fit instead. Dropped files do not open either window.
- The new item goes to the top left of the page and is selected. A photo is made smaller, if it is too big, to fit half the page's width and height. An embellishment is made smaller to fit the whole page. A paper scrap is sized to half the page.
- Double-click an empty photo frame to pick a photo for it. Adjust to Fit opens next. See "Adjust to Fit".
- Drop a picture file from the desktop onto the page to add it. See "Drag and Drop Assistant".
- The picture is copied into the scrapbook. Once the scrapbook is saved, the original file can be moved or deleted.
- Object > Embellishment (Ctrl+2) opens the picker. Its Clipart Search tab finds free clipart on the internet.
- Type a word and press Enter or Search. English words work best.
- Each picture has a badge: CC0 or PD. Both mean free to use. Hover over a picture to see its title, maker and source.
- Load More shows the next part of the results. Click a picture, and its Properties window opens. OK adds it to the page.
- A picture shows "Loading..." on grey while it comes. If it does not come, it is tried again a few times. Then it shows "No preview" with a faded icon.
- You can still click a picture that says "No preview" to try to add it.
- A drawing that would not show on the tile has a grey ground behind it. White drawings get it in the light look, and black ones in Dark Mode.
- You need the internet to add what you found, and to search for words not yet remembered. After that the picture is kept in the scrapbook. The words go to Wikimedia Commons, or to Openverse when Commons is busy.
- When Commons is busy, Openverse is asked too after about 2 seconds, and the first answer is shown.
- The window says the search is busy only when that takes longer than about 5 seconds. Then it tries again for about a minute.
- Openverse allows only a few searches a day, so the last few are kept for when Commons stays busy for longer.
- A new search or closing the window stops it.
- Searching the same words again shows the pictures at once, for up to 30 days. This works even when the search is busy or you are offline.
- The words and what was found are kept on this computer, not those only Pexels or Unsplash gave. Delete this folder to forget them: `~/.cache/openscrap/online-search` on Linux, `~/Library/Caches/openscrap/online-search` on a Mac, and `%LOCALAPPDATA%\openscrap\cache\online-search` on Windows.
- To find free photos on the internet, choose Object > Photo (Ctrl+1) or double-click an empty photo frame, then click the Stock Photos tab.
- Type a word and press Enter. For one shape only, pick Landscape, Portrait or Square.
- Each photo has a badge: CC0, PD, Pexels or Unsplash. Hover over a photo to see its title, photographer, license and source.
- Load More shows the next part of the results.
- A photo shows "Loading..." on grey while it comes. If it does not come, it is tried again a few times. Then it shows "No preview" with a faded icon.
- You can still click a photo that says "No preview" to try to add it.
- When Commons is busy, Openverse is asked too after about 2 seconds, and the first answer is shown.
- The window says the search is busy only when that takes longer than about 5 seconds. Then it tries again for about a minute.
- Openverse allows only a few searches a day, so the last few are kept for when Commons stays busy for longer.
- A new search or closing the window stops it.
- Click a photo, and its Properties window opens. OK adds it to the page. When you fill the empty photo frame, Adjust to Fit opens first. OK puts the photo in the frame.
- You need the internet to add a photo, and to search for words not yet remembered. After that the photo is kept in the scrapbook.
- The words go to Wikimedia Commons, or to Openverse when Commons is busy or has none of the shape wanted.
- Searching the same words again shows Commons and Openverse photos at once, for up to 30 days. Pexels and Unsplash photos are not kept, so they are asked again.
- To ask Pexels or Unsplash first, add your own key to the settings file: `pexels key = ...` or `unsplash key = ...`. The file is `~/.config/openscrap/settings` on Linux, and `%APPDATA%\openscrap\settings` on Windows. That service is then asked first. Restart openscrap after you change the file, as it is read only at start.

## Drag and Drop Assistant

The Drag and Drop Assistant opens when you drop a picture file from the desktop or a file manager onto the page. It asks what to make of the picture.

- Its choices are Photo (the default), Embellishment, Paper Scrap, Background and Background (tile). The arrow keys pick one.
- Background makes the picture the page's background, stretched over the page. Background (tile) repeats it across the page.
- OK adds the picture as chosen. Cancel skips only that picture. Enter is OK, and Escape is Cancel.
- A large picture can take a moment after OK. Cancel still skips it.
- The new item's top left goes where you let go.
- When you drop several files, the question comes for each one.
- Tick "Don't ask me this anymore" to skip the question from now on. To be asked again, untick "Automatically create object (don't ask)" in Edit > Preferences, Environment.

## Adjust to Fit

Adjust to Fit opens after you pick a photo for an empty photo frame, by double-clicking the frame or from Stock Photos. It asks which part of the photo the frame should show.

- A box on the photo keeps the frame's shape. Drag inside the box to move it, or drag a handle to resize it.
- OK puts the photo in the frame. Undo takes it back.
- Cancel leaves the frame empty. Enter is OK, and Escape is Cancel.

## Picture Properties

Object > Properties (Ctrl+Enter) opens the Properties window of the selected picture. A photo, an embellishment and a paper scrap each have one. The title says which: Photo Properties, Embellishment Properties or Paper Scrap Properties.

- You can also right-click the picture and pick Properties, or double-click a filled picture.
- Double-click an empty photo frame to pick its photo instead.
- Properties is greyed when nothing is selected, or when the picture is locked. Unlock a locked picture first. A text has its own window: see "Text Properties".
- The preview at the top shows the picture as the page will show it.
- Crop turns on a box over the whole picture in the preview. Crop is for a photo and an embellishment, not for a paper scrap.
- Drag a handle to change the box's size. Drag inside the box to move it.
- Ctrl+drag moves the box from anywhere in the preview.
- Ctrl+wheel makes the box larger or smaller.
- Keep aspect is ticked at first. It keeps the box's shape as you change it. Untick it to change the shape too.
- When the box's shape changes, the frame takes that shape. It stays inside its old size, around its middle. A pinned object keeps its frame.
- Press Crop again to turn it off.
- Change Picture... picks another picture. A photo or an embellishment shows the middle of it in the frame. A paper scrap's picture repeats across the frame.
- Transparency sets how see-through the picture is, from 0 to 100 %. It is greyed while Crop is on.
- Custom shape cuts the picture by a shape. It is for a photo and a paper scrap only.
- Select... picks the shape. Ticking Custom shape with no shape yet opens Select... at once. Cancel there leaves Custom shape unticked.
- Invert shape, greyed until Custom shape is ticked, shows the picture outside the shape.
- Shadow gives the picture a shadow. Settings... opens Shadow Settings. See "Shadow Settings".
- Adjust color, on the Advanced tab, turns color changes on. The sliders are greyed until it is ticked.
- Hue, Saturation and Lightness change the picture's colors. Hue and Saturation each have a Relative tick. With Relative, Hue goes from -180 to 180 and Saturation from -100 to 100. Without it, Hue goes from 0 to 360 and Saturation from 0 to 100.
- Lightness goes from -100 to 100.
- OK applies all the changes in one step, so one Edit > Undo (Ctrl+Z) takes them all back. Cancel changes nothing.
- The Help button in the window opens this topic.

## Shadow Settings

Shadow Settings opens from Settings... in the Shadow option of Picture Properties or Text Properties.

- Angle: the dot on the dial is on the side the light comes from. The shadow falls the other way. Type the angle, or turn the dial.
- Color, Distance, Transparency and Blur set the shadow. Distance is in pixels, up to 100 on its slider. Blur goes up to 50 on its slider.
- Global shares these settings with every other Global shadow on the page.
- OK keeps these settings for the window that opened it. OK in that window then applies them. Cancel changes nothing.
- The Help button in the window opens this topic.

## Text Properties

Caption (Ctrl+4), Ribbon Text (Ctrl+5) and Journal Text (Ctrl+6) each open a Properties window before the text is on the page. The title says which: Caption Properties, Ribbon Text Properties or Journal Text Properties. Object > Properties (Ctrl+Enter) opens the same window for a text that is already on the page.

- OK puts the text on the page, or changes the text, in one step. Undo takes that back. Cancel changes nothing. Escape is Cancel.
- Enter is OK in a caption and in ribbon text. In journal text, Enter starts a new line.
- The words are selected when the window opens. Type over them.
- OK with no words asks you to enter some text. The window stays open.
- The preview at the top shows the text as it will be, not turned. Without a graphics card, it shows the letters in the first colour only, with no outline, shadow or picture.
- You can also right-click a text and pick Properties, or double-click it. Properties is not for a locked text. Unlock it first.
- Spelling opens the Spelling window at the first wrong word. See "Spelling window".
- Wrong words get a red wave as you type. Press the Spelling button to go through them and fix them. Dictionaries are set up in Preferences, Spell Checker: see "Spell checker" under Preferences.
- Right-click a wrong word in the text box to fix just that word. The menu shows up to five suggestions, Ignore All, Add to Dictionary and Check Spelling.... Pick a suggestion to put it in place of the word. Ctrl+Z takes it back.
- The menu opens only on a wrong word, and only with "Check spelling as you type" on and a dictionary for your language. Escape closes the menu.
- The Help button in the window opens this topic.

### Settings tab

- Text: the box for the words. Journal text also has three buttons for left, centre and right alignment.
- Font: a list of the fonts on your computer and in your content folders. Each name is shown in its own letters. Hover over a name to see it plainly. The first row, Default, means no font name.
- While the list is open, the arrow keys, Page Up, Page Down, Home, End and typing a letter move the pick.
- Show only template-safe fonts, in Preferences > Content, shows only the fonts that come with openscrap. The text's own font still shows if it is not one of them.
- Bold, Italic, Underline and Strikethrough are buttons that stay down while they are on.
- Size is in points, from 1 to 1000. A caption has no size. It is stretched to its frame.
- Options: Shadow, with Settings... for its settings. Bendable gives a caption's top and bottom lines a bend point each. To bend the text on the page, drag its dots. See The page editor.
- Fill: Style is Solid Color, Color Blend or Image/Pattern. Second fill color is for Color Blend only. Transparency goes from 0 to 100 %.
- Image/Pattern: when no picture is picked yet, Select Image/Pattern opens. It shows the paper scraps, and Browse picks a file of your own. Cancel keeps the old style.
- In the preview, with Image/Pattern: Ctrl+drag moves the picture, Alt+drag turns it about its middle, and Ctrl+wheel makes it larger or smaller.

### Advanced tab

- Outline: Show outline, Color, Thickness and Transparency. The rest is greyed until Show outline is ticked. Thickness is in page pixels, from 0 to 10 on its slider. A larger value from a saved scrapbook stays, and the slider grows to show it.
- Spacing: Character, from 0 to 10. Line, from 0 to 10, for journal text only.
- Character Set: Script. It is saved with the scrapbook, but it does not change how the text is drawn.
- Curve Settings, for a caption (once Bendable is ticked) and ribbon text: Smoothness, from 0 to 1. For ribbon text also Connect endpoints, and Prevent overlapping characters with its Mode.

### Size and frame

- A new caption is as wide as its words are in their font, bold and spacing. Its height is set. When you change its words or font, the height stays and the width follows the words.
- A new ribbon text gets a curve big enough for its words. When the words no longer fit, the curve grows in the same shape. It never gets smaller.
- A new journal text starts 579 pixels wide (200 to the inch), and as high as its words need. When its words no longer fit, the box grows down. It never gets smaller.
- A pinned text keeps its frame, even if its words do not fit.
- Changing only the colours, outline or shadow keeps the frame.

## Spelling window

The Spelling window opens from the Spelling button in Text Properties. It goes through the wrong words of the text one at a time, with the text round each one.

- Ignore skips this word. Ignore All skips the word from now on.
- Add puts the word in your custom dictionary.
- Change replaces the word with the one in Change to. Change All does the same for every later match of the word.
- Suggest lists possible spellings for the word.
- Enter changes the word when Change to is filled in.
- Close, or Escape, ends the check. A note says when the check is complete.
- If there is no dictionary for your language, a note says so instead. See "Spell checker" under Preferences.

## Image Effects

The Effects menu works on the selected photo or embellishment. When several are selected, it works on the one selected last.

- Its commands are greyed for a text, a paper scrap, an empty photo frame and a locked object.
- Flip Horizontal and Flip Vertical mirror the picture. A crop moves with the flip, so the same part stays shown.
- Adjust Color opens the Properties window on its Advanced tab.
- Grayscale and Sepia are color settings, not new pictures. Adjust Color can change them or turn them off again.
- Remove Scratches, Blur, Sharpen, Crackle, Emboss, Gauze, Mosaic, Oil Painting, Solarize and Watercolor make a new picture file. The original file is left as it was.
- Remove Background is an extra. It is off until you turn it on. It hides the background of the selected photo or embellishment, and the picture file is not changed. See Remove Background.
- Advanced... opens the Image Effects window.
- Pick one of the 31 effects in the Effect list. The up and down arrow keys also move through the list.
- Set the effect, then click Apply to see it in the preview.
- You can apply several effects one after another. Undo takes back the last Apply. With a very large photo, Undo may skip some of the older ones, but it always gets back to the picture you started with.
- Default puts the picked effect's settings back to their defaults.
- OK gives the object the picture as it is shown. One Edit > Undo (Ctrl+Z) takes that back.
- Cancel changes nothing.
- Each effect opens with the settings it had at its last Apply.
- Oil Painting and Watercolor cannot be used on a picture with see-through parts. The window says so.
- "Processing image..." shows while an effect works. Cancel stops waiting for it.
- Drag the bottom right corner of the window to resize it.

## Red Eye Removal

Red Eye Removal takes away the red that a camera's flash gives eyes, in a photo or embellishment.

- Select the photo or embellishment, then choose Effects > Red Eye Removal....
- The dotted selection in the Preview marks the part that is changed.
- Drag the selection over the eye. Or click elsewhere on the picture to bring it there.
- Drag a corner of the selection to change its size. The Selection box shows the part inside it, zoomed.
- Saturation threshold (0-100 %, default 50) sets how strong a red must be. Lower takes paler reds too.
- Color range (0-60 degrees, default 15) sets how near pure red a color can be. Higher takes reds nearer to orange or pink too.
- Apply takes the red away inside the selection only. Do it again for the other eye.
- Undo takes back the last Apply.
- Default puts both settings back to their defaults.
- If no red is in the selection, the window says so.
- OK gives the object a new picture file. The original file is left as it was. One Edit > Undo (Ctrl+Z) takes that back.
- Cancel changes nothing.
- F1 or the Help button in the window opens this topic.
- Drag the bottom right corner of the window to resize it.

## Eraser

The Eraser hides parts of a photo or embellishment. The picture file itself is never changed, so erased parts can be brought back later, also after saving.

- Select the photo or embellishment. Then press E, choose Effects > Eraser, or click the Eraser toolbar button.
- Drag over the picture to erase.
- The four tool buttons are Erase, Un-Erase (brings back), Round brush and Square brush.
- Preview ticked: the erased part is gone, and the checkers show through.
- Preview not ticked: the erased part is shown under red, so you can see what to bring back.
- Brush group:
  - Size (1-500 px of the picture, default 50) sets the width of the brush.
  - Softness (0-100 %, default 40) sets how much of the edge fades.
  - Transparency (0-100 %, default 0) sets how much of the picture one stroke leaves. A second stroke takes more.
- Brush settings go back to their defaults each time the window opens.
- Save writes the eraser to a PNG file.
- Load takes an eraser from a picture file. White keeps, black erases. It is stretched to the picture's size.
- Reset brings the whole picture back.
- OK keeps the eraser. One Edit > Undo (Ctrl+Z) takes that back.
- Cancel changes nothing.
- The eraser turns over with Flip Horizontal and Flip Vertical, and it follows a crop.
- The window shows the picture without its Custom shape. The shape is applied on the page.
- F1 or the Help button in the window opens this topic.
- Drag the bottom right corner of the window to resize it.

## Remove Background

Remove Background is an extra. It is off until you turn it on. While it is off, it is not in the Effects menu, the right-click menu, the toolbars or the Customize window.

- To turn it on, add the line extras = remove-background to the settings file, then restart openscrap. The settings file is ~/.config/openscrap/settings on Linux and Mac, and %APPDATA%\openscrap\settings on Windows.
- Select the photo or embellishment. Then choose Effects > Remove Background. It is greyed for a text, a paper scrap, an empty photo frame and a locked object.
- It works best with a distinct subject on a plain or blurred background.
- It finds the main subject in the picture and hides the background round it. The picture file itself is never changed.
- "Processing image..." shows while it works. Cancel, or Escape, stops the work and changes nothing.
- If no clear subject is found, it says "No clear subject was found in this picture." Nothing was changed.
- If the background is already removed, it says so. If everything but the background is already erased, it says that. In both cases nothing was changed.
- If the picture already has an eraser, what was erased stays erased.
- The subject is found in the whole picture, not in the part shown by a crop. If a crop leaves out the main subject, that part may be erased whole.
- Ctrl+Z takes it back in one step.
- Touch up the edge in the Eraser window. Reset there brings the background back.
- While it is on, its command, its box and the object it worked on are outlined and marked Extra.

## Saving your scrapbook

- File > Save (Ctrl+S) saves the scrapbook to its project file. It is grey until you change something.
- File > Save As... makes a copy under a new name, in its own folder inside your Documents folder: openscrap, Projects, then the name.
- The name cannot be empty or hold these characters: \ / : * ? " < > |
- If the name is taken, openscrap asks before it replaces that scrapbook. If you say Yes, the old scrapbook's whole folder goes to the trash as "<name> (replaced)", so you can get it back.
- New, Open and Exit ask first when there are changes you have not saved. Yes saves and carries on, No drops the changes and carries on, and Cancel stops.
- A new scrapbook has a name and is saved from the start. Save keeps your changes in its project file.

## Opening a scrapbook

- File > Open... (Ctrl+O) shows the Select A Scrapbook window.
- It lists your scrapbooks, and the old ones you saved in the original (they are in Documents, Scrapbook MAX! 2.0, Projects).
- Pick a picture and press OK, or double-click it.
- To open a scrapbook kept somewhere else, press Browse and pick its project file.
- A scrapbook that takes long to open (for example one kept online only) shows a box. Press Cancel to stop and keep what was open.
- To delete a scrapbook, right-click its picture and choose Delete. It goes to the trash.
- You cannot delete the scrapbook that is open.
- The File menu lists the last ten scrapbooks you opened or saved. Pick one to open it.

## Pages

- Click a page tab to show that page.
- Page Down shows the next page and Page Up the previous one.
- Page > Add (Ins) adds a page after the last one. Pick Blank Page or a page of a theme, type a name, then press OK. A blank page is as large as the largest page of your scrapbook.
- Page > Remove (Ctrl+Del) removes the page shown. A scrapbook keeps at least one page.
- Page > Rename gives the page shown another name. No two pages can have the same name.
- Page > Duplicate (Ctrl+Shift+D) adds a copy of the page shown after the last one.
- Page > Import adds pages from another saved scrapbook. Pick the scrapbook on the left and a page on the right, Ctrl-click to pick more pages, then press OK. Their pictures are copied into your scrapbook when you save.
- Page > Organize changes the order of the pages. Pick a page in the list, press Move Up or Move Down, then OK.
- Page > Settings sets the page's background and size. See "Page Settings".
- A scrapbook has at most 250 pages.

## Page Settings

Page > Settings opens the Page Settings window, with the tabs Background and Size. OK applies the changes, and Cancel changes nothing. The Help button opens this topic.

- Background tab: Background color picks the page's colour.
- Tick Background image, then press Select... to pick a picture. The tick stays on once a picture is picked.
- Tile image repeats the picture across the page. Transparency goes from 0 to 100.
- Size tab: pick a preset from Presets, or type a width and height. Then choose the size units and the resolution. The first preset, 4K - Wide, sets pixels at 400 per inch. The others set inches at 200.
- Nothing changes until you press OK. A width or height that is not allowed is refused with a message.
- If you change the page size and the page has objects, openscrap asks whether the objects should change to fit. Yes scales them all to the new page and keeps the layout. No keeps each object's size and place. Cancel goes back to the window.
- Edit > Undo takes the change back.

## Pictures of your pages

- Page > Save As Image saves the page shown as one picture file.
- File > Publish To > Images saves every page in a folder you pick, one picture file for each page.
- Right-click a selected object and pick Save As PNG to save just that object as a PNG. Nothing behind it is saved. Select several objects to save them together in one picture.
- A picture can be a JPG, PNG or TIF file. Pick the kind under Image type.
- Preset Full Size makes one picture pixel for each page pixel.
- Preset Standard fits the picture inside 1024 x 1024 pixels.
- Preset Web/Email fits the picture inside 650 x 650 pixels.
- Preset Custom uses the Width and Height you type. The page keeps its shape, so it is never stretched.
- A Width or Height of 0 follows the other side. Both cannot be 0.
- The line Picture size says how large the picture will be.
- JPEG quality sets how good a JPG is. 100 is the best, and the file is the largest.
- Make background transparent, for PNG, leaves out the page's background. The objects stay.
- Publish To names each file after the scrapbook and the page, such as Trip - Page 2.jpg.
- Before it replaces a file, openscrap asks.
- Browse... opens the system's file window, so you can pick a place and a name.
- The ending you type there (.jpg, .png or .tif) sets Image type. With no ending, Image type stays as it is.
- Save As Image and Save As PNG start in your Pictures folder.
- Publish To puts its pictures in openscrap, Published Files, then the scrapbook's name, then Images, in your Documents folder.
- When the pictures are saved, a box says so. Its tick box "Open output folder" is ticked at first. OK opens the folder.
- The scrapbook remembers the folder it was published to when you save it.
- An empty photo frame is left out of the pictures.
- Cancel while saving stops the work. Pictures already finished stay. If there are any, openscrap says how many.
- If this computer's graphics cannot draw the pages, openscrap says so instead of opening the window.

## A PDF or web pages of your scrapbook

- File > Publish To > PDF makes one PDF file. It has one page for each page of your scrapbook, in the same order and the same size.
- Each PDF page is a picture of your page, so it looks just as it does in the page editor. The text cannot be selected or searched.
- Print resolution keeps each page at its own sharpness. Screen resolution makes smaller pictures, for a screen. Pick one under PDF.
- A page larger than 200 inches also works.
- The PDF's title is your scrapbook's name.
- Filename: if the name does not end in .pdf, openscrap adds it.
- A name with no folder goes in openscrap, Published Files, then the scrapbook's name, in your Documents folder.
- File > Publish To > HTML makes a folder of web pages. Open index.html in a browser to see page 1.
- Each web page shows the scrapbook's name, Previous and Next links, a link to every page, and its picture.
- The web pages have no scripts. They work offline, and the picture shrinks to fit a phone's screen.
- Preset works as it does for Publish To > Images. Web/Email is the default.
- JPEG quality sets how good the pictures are. The default is 70.
- If a file would be replaced, openscrap asks first.
- If an earlier publish made more web pages, the extra pages stay in the folder. Nothing links to them, so you can delete them.
- Browse... opens the system's file window, so you can pick a place and a name.
- Cancel while saving stops the work. Nothing new is written, and no old file is changed.
- An empty photo frame is left out of the pages.
- If this computer's graphics cannot draw the pages, openscrap says so instead of opening the window.
- When the PDF or web pages are saved, a box says so. Its tick box "Open output folder" is ticked at first. A PDF also has "Open PDF file", not ticked at first. OK opens what is ticked.
- The scrapbook remembers the place it was published to when you save it.

## Printing

- File > Print... sends the scrapbook to a printer. Pick the printer under Name.
- Print range is All, Pages from one page to another, or Current Page.
- Copies is how many copies, from 1 to 999. Collate keeps each copy's pages together. It is only for more than one copy.
- Properties... sets the printer's own options: one side or both sides, colour or grayscale, and draft, normal or best quality. Printer's own setting leaves each one to the printer.
- Tick Print to file to make a PDF file instead of printing. It goes in openscrap, Published Files, under the scrapbook's name, and is called "<name> - Print.pdf".
- Copies is off when you print to a file, because a file has the pages once.
- File > Print Setup... sets the paper and the layout.
- Size is the paper. Source is the paper tray, or Automatically Select.
- Size lists the papers the printer takes that openscrap knows. If the printer does not say, the usual sizes are listed. Envelopes are not listed.
- Until you pick a paper, the printer's own paper is used.
- Orientation is Portrait or Landscape. Landscape turns the paper sideways.
- Page Scaling has three choices:
  - Shrink large pages: a page prints at its own size, or smaller if it does not fit inside the margins. This is the default.
  - Fit to paper: a page is made as large as fits inside the margins.
  - Scale to size: a page is made as large as the height and width you type, in inches, centimeters or millimeters. It may be cut at the paper's edge.
- A page always keeps its shape, and sits in the middle of the paper.
- The margin is a quarter inch all round. A borderless paper has no margin.
- File > Print Preview shows the pages as they will print, over the whole window.
  - Next Page and Prev Page move from page to page. Page Down and Page Up do the same.
  - Two Page shows two pages side by side.
  - Zoom In and Zoom Out make the sheets larger or smaller.
  - Print... opens the Print window. Current Page is then the page you were looking at. Close, or Escape, closes the preview.
- The settings you OK in Print or Print Setup are kept until openscrap closes.
- Printing needs CUPS, the printing system on Linux and macOS.
- On Windows there are no printers yet. Use Print to file, or File > Publish To > PDF, and print that file.

## Templates

A template is a scrapbook kept as a file. Make a new scrapbook from it, or add its pages to one. You can make a template from your scrapbook, or use one someone else made.

### Export a template

- File > Export Template... opens the Export Template box.
- Template name holds your scrapbook's name. It cannot be empty, hold these characters: \ / : * ? " < > |, or start or end with a dot.
- Blank Scrapbook is not a name you can use.
- Tick the options you want:
  - Remove photos: the photo frames stay, but empty. Ticked at first.
  - Optimize embellishment sizes: makes big embellishments smaller, to the size the pages show them. Not ticked at first.
  - Ungroup/unpin/unlock objects: takes groups apart, and unpins and unlocks every object. Ticked at first.
- Optional Details: Designer, Tags, Website, Email and Copyright. Tags start with your scrapbook's tags, and are a list separated by commas. Designer, Website, Email and Copyright are kept for the next export in this session.
- Press OK. The template is saved to your Documents folder, in openscrap, Templates, as the name and .sm2t.
- Your scrapbook is not saved by the export. Only the template is written.
- If a template has the same name, openscrap asks before it replaces it.
- Export Complete has Open templates folder, ticked at first. Press OK to open the Templates folder. Untick it to stay where you are.

### Import a template or a gallery pack

- File > Import Template... opens a file window.
- Pick a template (.sm2t or .smt), or a gallery pack (.smb). Files of type shows only one kind.
- A template is copied to openscrap, Templates. It then shows in New and in Page > Add.
- A gallery pack puts its pictures in openscrap, Gallery, in the folders the pack names. Its templates go to openscrap, Templates.
- If a file with the same name is already there, openscrap asks before it replaces it. For a pack, one question covers all the files that would be replaced. Files that are already the same are not asked about. Two files of one name in a pack are both kept: the second gets a number.
- A file that is not a template or a gallery pack is refused with a message.
- After an import, press Details... to see where each file went.
- A pack's fonts are not installed. The box says so, and Details lists each font. Install them yourself, as you would any font.

### Where the files go

- Your templates: openscrap, Templates, in your Documents folder.
- Pictures from a gallery pack: openscrap, Gallery, in your Documents folder. Pick a picture from that folder to use it.
- New and Page > Add list these, and the built-in themes.

## Preferences

Edit > Preferences opens a window with six pages. Pick a page on the left. OK keeps your choices for the next start. Cancel drops them.

- Document: auto-saves, and how many changes Undo can take back.
- Environment: the colors of selected, grouped and pinned objects, the stage color, and whether a dropped picture is made at once.
- Content: Show project files, ticked by default. Untick it and File > Open no longer lists the scrapbooks you made with the original.
- Content, Fonts: Show only template-safe fonts, unticked at first. Ticked, the font lists in the text windows show only the fonts that come with openscrap.
- Spell Checker: which words are checked as you type, whether wrong words are put right, the custom dictionary and the main dictionaries. See "Spell checker" below.
- Blank Project Defaults: the size of the page a Blank Scrapbook starts with. At first it is 4K - Wide, 3840 by 2160 pixels, at 400 pixels per inch. Picking 4K - Wide sets pixels at 400 per inch. Picking any other preset sets inches at 200 per inch.
- Display Quality: how pictures are smoothed when zoomed out, when zoomed in, and while you drag.

### Auto-saves

- While you work, openscrap copies a changed scrapbook every 30 minutes. Change the interval on the Document page.
- The copies are in Documents, openscrap, Auto-Save. Each copy is a folder named after the scrapbook, then " - auto-save" and a number.
- Your scrapbook's own file is not changed.
- The oldest copies are deleted when there are more than the purge level, which is 5 by default. Copies of all your scrapbooks count together. Deleted copies do not go to the trash.
- To get a copy back, press File > Open... (Ctrl+O), then Browse, and pick the project file inside the copy's folder.
- When you save a scrapbook opened from a copy, openscrap asks for a name, and offers the scrapbook's own name.
- If openscrap crashes, a message window says where the newest auto-saved copy is. Check that it is the scrapbook you were working on.
- The same message names the file the error was written to, crash.txt, beside the settings file. It is not sent anywhere.

### Spell checker

openscrap uses the dictionaries on your computer first. It brings one of its own: English (US).

- Linux: install the hunspell package for your language from your distribution, for example hunspell-en_us on Arch.
- Windows and macOS: LibreOffice's dictionaries are found if LibreOffice is installed. Otherwise, pick a .dic file with Add > From a file... on the Spell Checker page. Its .aff file must have the same name, beside it.
- The usual dictionary is the one for your system's language. The English (US) one that openscrap brings is used for English when your system has no dictionary that fits. It is also used when the language is not known.
- English (US) marks British spellings such as "colour" on an English (UK) system. Install an en_GB dictionary, or add one with Add > From a file..., to fix that.
- For other languages, such as French, install a dictionary for yours. If there is none, pressing Spelling shows a note that says so.

## Help window

- Pick a topic on the left to read it on the right.
- F1 in any window opens this Help on that window's topic. A window's Help button does the same.
- In the main window, F1 opens this Help where you left it, or on the first topic.
- The menu topics list every command with its shortcut and what it does.
- You can keep this window open while you work. Drag its title to move it and its edges to resize it.
- Close it with the cross at its top right.

## About box

Help > About openscrap (F12) shows openscrap's version. Click anywhere or press Escape to close it. F1 closes it and opens this topic.
