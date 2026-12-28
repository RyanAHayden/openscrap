# Page tabs and Undo across pages (T22)

Checked live on 2026-12-25 on the full install (2.0.7) under Wine.
Setup: headless sway and Xwayland, 1270x860 Wine desktop.
Project: the photo sample, with its page copied as "Page 2".
Each page has a paper scrap and a 300x200 photo at the top left.

- The full install needs no activation (see research/activation.md). The check ran on it.

## Tab strip

- Sits just under the toolbars, left-aligned, starting about 5 px in.
- Strip colour: 245, 245, 245.
- Each tab has a small page icon, about 11x14 px.
  - Face: blue-grey, about 181, 192, 219, with a gradient.
  - Outline: 122, 137, 171.
  - Light right edge: 234, 245, 251.
  - White band at the top.
- The page name follows the icon, in the system font, black.
- A tab with "Page 1" is about 66 px wide.

## Shown tab

- White face.
- 2 px taller than the other tabs.
- Top and left edges grey 177.
- Right edge black, with a grey 166 line outside it.
- Open at the bottom, joined to the area below.

## Other tabs

- No face. They show the strip colour.
- Only a grey 166 line closes their right side.

## Under the tabs

- A black baseline, with a white line under it.
- The baseline is broken under the shown tab.
- Then a few strip-coloured rows.
- Then a grey 166 line.
- Then the grey stage, colour 220.

## Switching pages

- Clicking a tab shows that page.
- The selection is not carried to the other page. Each page keeps its own (T25, below).

## Undo across pages

- Undo is one history for the whole project, not one per page.
- Moved the photo on Page 1, then clicked the Page 2 tab. Undo stayed enabled.
- Ctrl+Z on Page 2 undid Page 1's move. The view did not switch pages.
  - Page 2 looked unchanged.
  - Undo went grey and Redo lit.
- Back on Page 1, the photo was back in place and selected.
- Then: Redo on Page 1, a move on Page 2, and two Ctrl+Z on Page 2.
  - Both moves were undone, in reverse order, from Page 2.

## openscrap (as of T22)

- Tabs now drawn to match the original (src/editor/pages.rs, `tab_look`).
- Differences:
  - The font is egui's default, not the system font.
  - The icon has no gradient.
- Undo is one history for the whole project since F19: each entry records its page's index,
  and Undo or Redo changes that page without switching to it (src/editor.rs `Editor::undo`).
- Since F27, going back to the page an Undo changed selects the item it put back, as the
  original does. Since T25 a Redo does the same, and each page keeps its own selection while
  another is shown (`Editor::note_restored`, `Editor::show_page`).

## Selection across pages (T25)

Checked live on 2026-12-25 on the full install (2.0.7) under Wine, same setup and project
(copy in context/dumps/t25/).

- Each page keeps its own selection while another page is shown:
  - Photo selected on Page 1, Page 2 shown (nothing selected there), Page 1 shown again: the
    photo is still selected.
  - Nothing selected on Page 1: still nothing after going to Page 2 and back.
  - (T22's "the selection is not carried to the other page" holds: Page 2 shows its own.)
- Undo from Page 2 selects the item it put back on Page 1, even when nothing was selected on
  Page 1 before leaving it. It stays selected after leaving Page 1 and coming back again.
- Redo from Page 2 does the same: back on Page 1, the item the Redo moved is selected.
- Two moves on Page 1 (photo, then the brick paper), nothing selected, two Ctrl+Z on Page 2:
  back on Page 1 the photo, put back by the last Undo, is selected.
- Screenshots: context/screenshots/t25/ (02 to 13).
- On the page shown (no page switch), checked on Windows in T33 (`windows-vm`, T30's `turnedbare.sbm`): a frame
  moved down, then a click on the stage (status bar shows the page, 2400x2400: nothing selected), then Ctrl+Z: the
  frame goes back and is selected (handles, status bar 1038x519). Another click on the stage, then Ctrl+Y: the
  frame moves again and is selected. So Undo and Redo select their item on the page shown too.
  Screenshots: context/screenshots/t33/u1-moved.png to u4-redone.png.

## The Page menu

What F40 measured on 2026-12-26 on the full install (2.0.7) under Wine, before the clean-room rule. Written down by
F40a1 from F40's own summary; the original was not run again.

- Menu order: Add (Ins), Remove (Ctrl+Del), Rename..., line, Import..., Duplicate (Ctrl+Shift+D), Organize...,
  Save As Image..., line, Settings... None is ever greyed: what cannot be done is said when it is asked for.
- The windows' fields are in `research/ui-inventory.md`, section 5. Import is in `research/import-pages.md`, Settings
  in `research/page-settings.md`.

### Add

- Window "Add Page", tab "Select a Theme:", 4 per row: Blank Page, then each theme's pages, by the names in the
  template's `_pagemap.xml`.
- "Give Your Page A Name:" has the default name, selected. Picking a theme does not change it.
- Default name: the lowest "Page N" no page has. Pages 1, 3 and 4 give "Page 2".
- The new page goes after the last one and is shown.
- A blank page is white and as large as the scrapbook's largest page by area, not the page shown. With pages of
  1000x1000, 2400x1600 and 1600x2200 it was 2400x1600, from Page 1 and from Page 3.
- A theme's page keeps its own size and background.
- No name: box "Notice", warning sign, "Enter a page name."
- Name taken: box "Duplicate Page Name", "A page with the name "Page 4" already exists in your scrapbook. Please
  choose a new name for this page." Capitals count: "page 4" was accepted beside "Page 4".
- After either box the window is back as it was.

### Remove

- Box "Confirm Delete", question sign, "Are you sure you want to delete this page?", Yes (default) and No.
- Then the next page is shown, or the last one when the last was removed.
- The only page: no question. Box "Could Not Delete Page", warning sign, "The current page cannot be removed from your
  project because it is the only page. All projects must have at least one page in them."

### Rename

- "Rename Page", "Please enter your new page name:", the name it has now selected, OK and Cancel.
- No name: "Please enter a page name."
- Name taken: "The specified page name already exists. Please choose a different name." Capitals do not count here, and
  the page's own unchanged name is refused too.
- Spaces around a name are kept.

### Duplicate

- No window. The copy goes after the last page and is shown. It has the same size, background and objects.
- Its name is the default name of Add.

### Organize

- "Organize Pages": the pages' names, the page shown selected.
- Move Up is greyed on the first page, Move Down on the last.
- OK with a new order: the same page stays shown.
- OK with the same order: no Undo step, and Redo stays.

### Undo

- Each of the five is one step, in the one history of the whole project.
- Add and Duplicate: Undo shows the page that was shown when it was made, even when another is shown now. Redo shows
  the added page.
- Remove: Undo shows the page that came back. Redo made while another page is shown leaves that one shown.
- Rename: Undo and Redo show the renamed page.
- Organize: Undo and Redo show the page that was shown on that side of the change.

### Limit

- At 250 pages Add and Duplicate say so at once; the box is in `research/activation.md`.

### openscrap (F40)

Built as above (`src/app/page_dialogs.rs`, `src/editor/pages/list.rs`), with these differences, all on purpose:

- Add refuses a name that differs from another page's only in capitals, as Rename does. Two such tabs look alike, and
  on Windows files named after the pages could not both exist.
- The default name also skips a number taken with other capitals ("page 3").
- Rename takes the page's own name and closes with nothing changed. Changing only its capitals works.
- Spaces around a name are dropped, so a name of only spaces is no name.
- The limit's message says openscrap. Organize's Help opens the Pages topic of openscrap's Help.
- In Organize the up and down arrow keys select another page.
- Of equally large pages, a blank page takes the first one's size.
- A theme page's pictures wait in a temporary folder until a save copies them into the scrapbook, and only those the
  page shows. One named as a different picture of the scrapbook gets `name_1` (B18), as in Page > Import.

## Screenshots

- Git-ignored folder: context/screenshots/t22/.
  - 01-open through 08-page1-after-two.png
  - tabs-original.png
  - tabs-openscrap.png
- Project used: context/dumps/t22/t22-pages/.
