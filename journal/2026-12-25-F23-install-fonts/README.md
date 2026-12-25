# F23: the page renderer finds the fonts in the user's install

Text items are now drawn in the font they name when that font is in the user's install, not only when it is a system font.

## What I did
- The original's installer puts about 40 fonts in `C:\windows\Fonts`. Under Wine that is `<prefix>/drive_c/windows/Fonts`, next to the install, not inside it.
- `src/page_render.rs`, `TextLayouts`:
  - `add_font_file` registers one font file and returns its family names.
  - `add_font_folder` registers a folder's `.ttf`, `.otf` and `.ttc` files, once per folder. Files that are not fonts are passed over.
  - `add_fonts_for_root` adds the font folders that go with a picture folder.
- `font_folders_for(root)` finds those folders: the root's own `Fonts` folder, and the Wine prefix's `windows/Fonts` when the root is under a `drive_c`.
- `scene_with` adds the fonts for each of `Images`' folders before it draws. The editor already adds the install as a picture folder, so the editor finds the install's fonts without any change to the editor.
- Windows names: fontique calls a font by its own family name (`Ubuntu`), but Windows programs like the original use the Windows family name (`Ubuntu Light`).
  - `windows_family_names` reads name 1 from the file's Windows names.
  - The font is registered under that name as well.
  - Name matching ignores case.
- `tests/page_render_fonts.rs`:
  - Registers egui's Ubuntu Light font file from a scratch folder. Every glyph run of the text uses that file's data, under both names.
  - Checks the fallback to sans-serif, finding the Wine prefix's Fonts folder, and finding kawoszeh in the real install.
  - Draws the crafty page with and without the install. The ribbon's pixels change (90 of them), and its words start where the original's do.
- New dev-dependency: `epaint_default_fonts` (already in the build through eframe). It gives the test a font file that is not a system font, so no font file goes into git.

- After the spec review:
  - A font folder that is not there yet is tried again next time.
  - Windows names are not added for font collections (`.ttc`), because one name would cover every font in the file.
  - Windows name records in encoding 10 are read too.
  - Kept the Wine prefix's `windows/Fonts` lookup and the Windows names, though the brief did not name them: without them kawoszeh is not found, and the original's font names do not match.

## What I found
- With kawoszeh, the crafty ribbon's ink spans columns 84 to 126 in our page. In the original's 136 px page image it spans 83 to 122.
  - Our words are about 10% wider than the original's.
  - The original saves the font as `Height` 166.67 (60 pt). If that is the Windows cell height (ascent + descent = 1.278 em for kawoszeh), the em size would be 47 pt. That would make our words narrower than the original's, which does not fit either.
  - I filed a research follow-up (R20) rather than guess.

## Not verified
- How the running original sizes text from `Font Height` (cell height or em size). The only images here are 136 px page images, and the numbers above disagree both ways.
- The original's ribbon looks bolder in its page image. That may be its shadow (`Shadow Enabled="1"`), which openscrap does not draw yet. Not checked.
- Fonts installed on a real Windows machine (not Wine): `font_folders_for` only knows the Wine layout and a `Fonts` folder next to the pictures. On Windows the system's fonts folder already holds them, and fontique reads it as a system folder. Not tested, because there is no Windows machine here.
