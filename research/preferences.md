# Preferences (F49)

Findings and decisions from F49. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md` section 5, "Preferences". Terms are in GLOSSARY.md: Project file, Page renderer,
Drag and Drop Assistant, Scrapbooks folder, Page Settings, Handle, Stage.

## The window

- Edit > Preferences opens a plain window titled "Preferences".
- Six pages in a list on the left: Document, Environment, Content, Spell Checker, Blank Project Defaults, Display Quality.
  Performance and Email are not here. See "Left out" and "Left for later".
- Bottom left: OK, Cancel, Help. Help opens the Preferences topic of the help.
- Nothing changes until OK. Cancel drops the changes.
- Escape is Cancel, unless a list or colour box is open over the window.
- Enter is OK, unless a button or other control has the focus.
- Up and Down arrows move between the pages when nothing has the focus.
- OK with a wrong blank page size keeps the window open on Blank Project Defaults, and says what is wrong.
- If the settings file cannot be written, the preferences are still in force for this run. The window says they
  "could not be kept for the next start."

## The settings file

- The preferences are kept in `openscrap/settings` in the config folder: `$XDG_CONFIG_HOME` or `~/.config` on
  Linux, `%APPDATA%` on Windows.
- Each preference that is not at its default is one line: `name = value`. The name is in small letters, for example
  `undo levels = 20`.
- A default is not written. Only the non-default ones are.
- Exception: the blank page lines (width, height, unit, resolution, resolution per) are written all together when the
  size is not the default, or not at all.
- Older versions wrote only the lines that differed from 8 by 8 inches at 200 per inch. So when a file has some blank
  page line, a missing one is read as 8 by 8 inches at 200 per inch. A saved 12 by 12 therefore stays at 200.
- Other lines are kept as they are: the lines other parts of the app keep there, and comments after `#`.
- A line that cannot be used is reported on stderr, for example
  `settings file, line 4: undo levels cannot be "500"`. That setting then has its default. The other lines still count.
- A wrong blank page size puts the whole Blank Project Defaults back to the default size.
- When OK writes the file, every named line is written again from the values now in force. A bad line goes then.
- The file is written only when its text would change.
- Two keys for the Stock Photo Search: `pexels key = ...` and `unsplash key = ...`. They are only in this file, not in the window.
- `dark mode = yes` is the Dark Mode choice made in View, not in the window. Unticked is the default, so there is no
  line then. The line does nothing while the `dark-mode` Extra is off. See `research/ui-colours.md`, "Dark mode".

## Decisions (research was silent)

### Undo levels

- The inventory names no page for Undo levels. So it is on Document, in a group "Undo": "Undo levels:" 1 to 100,
  "Changes". The default is 10, as the app had it.
- With fewer levels, the oldest changes are dropped at once.

### Auto-save

- Document, group "Auto-Save": "Enabled" (ticked at first), "Interval:" 30 Minutes (1 to 999), "Purge level:"
  5 Documents (1 to 100).
- Every interval, a copy is made if the scrapbook has changes that are neither saved nor in the last copy.
- The copy is a whole scrapbook: its project file and its pictures. Each picture is hard-linked where the disk
  can do it, otherwise copied.
- Copies go to `Documents/openscrap/Auto-Save/`, in a folder named "<name> - auto-save <number>". The number goes
  up from the newest copy.
- The scrapbook's own file is never touched.
- A copy of a copy keeps the original name. The part after " - auto-save " is dropped.
- Purge level is how many copies are kept in total, over all scrapbooks. The oldest are deleted for good, not to
  the trash.
- The copy that is open is never deleted. Nothing else in the folder is deleted either. Only folders with a project
  file of their own name count as copies.
- No copy is made during a drag. It is tried again a little later.
- A copy that cannot be made is said once, in a notice. It is said again only after a copy is made and another
  fails.
- To get a copy back: File > Open > Browse, then pick the copy's project file inside its folder.
- Saving a scrapbook opened from a copy asks for a name. It offers the original scrapbook's name.

### Colors

- Selected, Grouped and Pinned set the outline of the selected object, group or pinned object. Stage sets the grey
  round the page. In Dark Mode the default stage is dark, and a picked colour is kept.
- An outline's handles get a lighter edge of the same colour. The default Selected colour keeps its own handle edge.

### Drag and Drop

- "Automatically create object (don't ask)" remembers the choice made in the Drag and Drop Assistant.
- Ticked here first, it means Photo.
- Unticked, the question comes back.
- "Don't ask me this anymore" in the Assistant ticks it. It is kept in the settings file, so it lasts across starts.

### Content

- The group is titled "Content From Scrapbook MAX! 2". The inventory had "Content From Previous Versions".
- One box: "Show project files", ticked by default. Unticked, the user's own scrapbooks in
  Documents/Scrapbook MAX! 2.0/Projects are not listed in File > Open.
- Hiding content only leaves it out of the list. Pictures already in a scrapbook still show.
- openscrap no longer reads a Scrapbook MAX! 2 install (task C6a), so there is no template or gallery set to show.
  The boxes for those were taken out. See "Left out".
- Group "Fonts", built in F47: one box, "Show only template-safe fonts", unticked at first. Ticked, the font lists
  of the text Properties windows show only the families in openscrap's own Fonts folder. It is kept as
  `only template-safe fonts` in the settings file. See `research/text-properties.md`.

### Blank Project Defaults

- Width, Height, Size units, Resolution, Resolution units. The same size tab as Page Settings, with its presets.
- The default is ours, by the person's decision of 2026-12-28: 4K - Wide, 3840 by 2160 pixels, at 400 pixels per inch
  (9.6 by 5.4 inches in print). It replaces F92's default, Letter - Wide, 11 by 8.5 inches at 400. The original's
  default is 8 by 8 inches at 200.
- Presets: 4K - Wide (3840 x 2160) is the first entry, then the original's 13. There are 14 presets and Custom. Each
  preset is a whole page size with its unit and resolution. The list is shared with Page Settings.
- A size shows as a preset only when width, height, unit and resolution all equal that preset's. The one exception is
  11 by 8.5 inches at 400 per inch, which still shows as Letter - Wide, because blank scrapbooks started with it for a
  while. So 4K changed to Inches (9.6 x 5.4) shows as Custom.
- Picking 4K - Wide sets pixels at 400 per inch. Picking any other preset sets inches at 200 per inch.
- Limit: a person who was on, or pressed OK with, the former default Letter - Wide at 400, or 8 by 8 inches at 200 in an
  older version, has no blank page line in the file. That cannot be told from never having chosen, so they get 4K for
  new blank scrapbooks. A settings file that has only some blank page lines reads the missing ones as 8 by 8 inches at 200.
- Blank Scrapbook in New uses these. That is so also when a theme named Blank Scrapbook is in the built-in or the
  user's Templates.
- Page > Add keeps following the largest page.
- Same limits as Page Settings: 1 to 30000 pixels a side, resolution up to 2400 pixels per inch, at least 1.

### Display Quality

- The Page renderer has three ways to draw a picture: nearest neighbor, bilinear, bicubic. Mitchell, lanczos and
  area average are not offered.
- "When zoomed out" (below 100%): default bilinear.
- "When zoomed in" (100% and above): default bicubic. The original's default is lanczos, which we do not have.
- "For temporary images" (while something is dragged): default bilinear.
- Only the screen changes. Thumbnails and exports are drawn as before.

### Spell Checker

- Built in F61. The options, the custom dictionary and the main dictionaries are in `research/spelling.md`.

## Left out

- File associations (Document): no meaning here.
- The whole Performance page (memory usage, page cache size, thumbnail provider): no meaning here.
- "Show templates", "Show gallery content" and "Exclude duplicate categories" (Content): built, then taken out when
  main's task C6a removed the Scrapbook MAX! 2 install. With no install, nothing is there to show.

## Left for later

- Email page: no email feature yet.

## Not verified

- What the original's auto-save writes, and where.
- What the original's purge level counts: copies per scrapbook, or all of them.
- The original's limits for the interval, Undo levels and purge level. The limits here are ours.
- Which page of the original holds Undo levels.
