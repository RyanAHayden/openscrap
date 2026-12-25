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
- The selection is not carried to the other page.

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
  original does (`Editor::note_undo`). Any other page switch clears the selection.

## Screenshots

- Git-ignored folder: context/screenshots/t22/.
  - 01-open through 08-page1-after-two.png
  - tabs-original.png
  - tabs-openscrap.png
- Project used: context/dumps/t22/t22-pages/.
