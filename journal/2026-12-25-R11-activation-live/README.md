# R11: live checks for activation

Ran the two live checks left by R6 on the full install and recorded the results in `research/activation.md`.

- Headless sway at 1280x900 + private Xwayland + `wine explorer /desktop=` got the app running at full size.
- 250 pages: the limit message ("Cannot Add Page", "limited to 250") appeared on the 251st Add Page.
- Save As PNG on an embellishment: written file is a valid 400x398 RGBA PNG; no gate, no watermark.
- Tried first: the app directly on Xwayland without a Wine desktop; it died with X BadWindow on UnmapWindow.

## Not verified

- Full text of the page-limit message (clipped by the screen edge).
- Save As PNG for text, photo or group objects.
- Why the PNG is 400x398 against the on-screen size.
