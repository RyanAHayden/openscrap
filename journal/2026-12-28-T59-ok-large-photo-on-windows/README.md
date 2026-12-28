# T59: OK in Adjust to Fit with a large photo, on Windows

Passes. On Windows, OK with a 6000 x 4000 photo in an empty photo frame no longer freezes the App window. OK takes no longer than Cancel. No product code changed.

This is about OK only. Picking the photo, before OK, still holds the window for about 0.8 s on this machine, with a small photo too: see Found, and R23.

The driver, `ui.py`, is already in this folder.

## What I did

- Ran it in the windows-vm: Windows Server 2025, 4 processors, no graphics card. Windows' software renderer draws.
- Release builds (x86_64-pc-windows-gnu):
  - now: main at 5b8133a, which has B50.
  - before: 9042931, main just before B50 landed.
  - Symbols stripped.
  - Microsoft's two DXC files beside the program, so pages are drawn.
- B50's own test on Windows, release: `ok_with_a_large_photo_does_not_hold_the_window_up` passed.
  - Best longest frame, shown / at once:
    - Adjust to Fit: 4.0 / 4.7 ms.
    - New photo: 4.0 / 3.6 ms.
    - Change Picture: 4.1 / 3.4 ms.
  - No single try went over 11.1 ms.
  - Reading the file alone took 297 ms.
  - These frames leave out drawing to the screen.
- Real App window, driven with the mouse by `ui.py`:
  - Double-click the empty photo frame.
  - Pick the photo, then OK in Select Photo.
  - Wait 4 s (3 s without DXC), then OK in Adjust to Fit.
  - The driver asks the window for an answer (WM_NULL) without a pause, and notes the longest wait.
  - Any redraw costs about 200-300 ms there, because of the software renderer.
  - The driver's clock starts about 80 ms after the mouse button is let go. So a wait that began at once can be up to about 80 ms longer than written here. It is the same for before, now and Cancel, so they can still be compared.

## Longest wait in ms, per try

- With DXC:
  - before: 506, 349, 387.
  - now: 217, 218, 271.
  - Cancel instead of OK (now): 311, 280, 309.
- Without DXC (the page shows stand-ins):
  - before: 583, 503, 849, 391.
  - now: 354, 359, 338, 313.
- The photo was seen on the page afterwards.

## OK while the photo is still being read

- 6000 x 4000 is read too quickly there to hit, so a 12000 x 8000 photo was used.
- OK was clicked 0.9 s after the pick. Pictures showed which clicks landed.
- Longest wait where the click landed:
  - before: 929, 1038, 998.
  - now: 912, 888, 861, 862, 831, 823.
  - Cancel at the same moment (now): 840, 867, 890, 299.
- So OK now adds nothing over Cancel.
- This does not show a clear difference from before either. The in-process test above is the evidence for that case.

## Found

- Every pick of a photo has one wait of about 0.7-0.9 s, before or as Adjust to Fit shows it.
  - Same for 1200 x 800, 6000 x 4000 and 12000 x 8000 photos.
  - 18 picks: 17 of them took 726-944 ms, one took 328 ms. First and second pick in one run.
  - So it is not the reading of the file, and not OK.
- The cause was not looked for. It may be only the software renderer.
- Filed as follow-up R23 (plan item, low priority, `research/gui-stack.md`).
- B47's test `a_large_photo_is_read_beside_the_window` failed on Windows by a little: Adjust to Fit's best longest frame was 17.0 ms, limit 16 ms (tries 17.0-43.1).
  - Not a freeze a person sees.
  - Also in the same follow-up.

## What failed or misled

- The first "before" build was really today's code. `git archive` gives files old dates, so cargo with a shared target folder thought nothing had changed. It finished in 0.24 s, which showed it.
  - Rebuilt with its own target folder and fresh dates.
  - Checked that a text B50 added is missing from it.
- The first "OK at once" rounds with 6000 x 4000 were thrown out: the second click came before Adjust to Fit was open.
- An ssh command that read the script's stdin swallowed the step list. Use `ssh -n`.

## VM state

- The VM is shared: lumen's test host uses it too.
  - It was stopped when this began, checked not in use, and is stopped again.
- Removed:
  - `C:\t59`.
  - The scheduled task.
  - The three photos in Pictures.
  - openscrap's settings folder (it was not there before).
- The openscrap content folder in AppData\Local was there before. The newer build refreshed the built-in content in it.
- The Mac (the person's MacBook) is off limits to agents. The task asked for Windows or a Mac, so no Mac was needed.
- The other machines within reach were not tried: the ones known here are Linux, or a work laptop that is not for this. The iOS simulator is neither Windows nor a Mac.
- Nothing is handed to a person: the check asks for Windows or a Mac, and Windows was run.

## Not verified

- macOS.
- A real graphics card on Windows.
- Windows 10 or 11.
- Photo Properties (new photo, Change Picture) in the real Windows window. Only the test covers them.
- The busy pointer while OK waits.
- A photo from a real camera. The photo used was made: red with noise, 2.2 MB.
- The cause of the 0.8 s wait.
