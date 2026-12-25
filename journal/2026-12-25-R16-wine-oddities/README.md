# R16: the two Wine oddities from R8

## What I did
- Copied the Wine prefix (own copy, so other runs are not disturbed), private Xwayland :61, XTEST driver.
- Wine: stepped through Image Effects (fast Up/Down, Apply per step), opened Red Eye Removal and Advanced on an embellishment, a small embellishment and a photo.
- Windows VM (`windows-vm`): installed the full installer with `/S`, drove it through a scheduled task in the console session, repeated the Apply and fast-stepping checks.
- Findings are in `research/ui-inventory.md`, section "R16 findings".

## Results
- Silent exit: not reproduced. New Wine fault found: Apply hangs on "Processing image..." (never ends). Works on Windows. Fast stepping and an Apply loop did not kill the app on Windows.
- No dialog for Advanced/Red Eye: not reproduced on Wine or Windows. Guess: dialogs off-screen after the compositor re-tiled the private Xwayland window.

## What failed
- Windows screenshots became black or showed a 3200-wide virtual desktop (the VM's streaming display); the process check was used instead.
- Fast Apply loop on Wine hung at the second effect, so it could not test the whole list.

## Side effects
- Windows VM: app left installed in `C:\Program Files (x86)\Scrapbook MAX! 2.0`; container stopped again. My installer copy and screenshots there were deleted.
- `context/wine-r16` (git-ignored prefix copy) was deleted at the end. The private Xwayland :61 was not stopped (its pid was not kept).

## Not verified
- Real Photo CD and Slideshow CD dialogs: no burner under Wine or the VM; not tried to fake one.
- Order Prints Online and the send-mail form: not opened (need browser or mail client); not tried.
- Cause of the original silent exit: never happened again.
- Off-screen dialog guess: not tested.
- On Windows only the apple embellishment was tested; the app was not activated.
