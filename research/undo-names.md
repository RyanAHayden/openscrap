# Undo and Redo step names (F89)

The Edit menu names the step that Undo or Redo would take back or put back.

## Rules

- With a step to undo, the Undo row reads "Undo" and the step's name, e.g. "Undo object move".
- With a step to redo, the Redo row reads "Redo" and the step's name, e.g. "Redo delete object(s)".
- With nothing to undo or redo, the rows say just "Undo" and "Redo".
- The name stays with the step when it goes from Undo to Redo and back.
- Toolbar buttons and their tooltips, and the Customize window, still say Undo and Redo.
- Fallback for a step with no name: "page change". No command uses it; only tests do.

## Names seen in the original

- object move
- paste object(s)
- delete object(s)
- group objects
- pin object(s)
- lock object(s)
- unlock object(s)

## Names openscrap decided itself

The research is silent on these.

- object resize, object rotate (dragging handles; arrow keys are object move)
- bend text, add control dot, change bendable
- cut object(s), ungroup objects, unpin object(s)
- bring object(s) to front, bring object(s) forward
- send object(s) backward, send object(s) to back
- align object(s), distribute object(s)
- make same width, make same height, make same size
- add photo, add embellishment, add paper scrap, add caption, add ribbon text, add journal text
- fill photo frame, change properties, clear image, restore aspect
- change page background, change page settings
- flip horizontal, flip vertical, grayscale, sepia
- picture effect (Effects > Advanced, the direct effects and Red Eye Removal)
- change eraser (Eraser, and the Remove Background extra)
- add page (also each imported page), duplicate page, remove page, rename page, organize pages
