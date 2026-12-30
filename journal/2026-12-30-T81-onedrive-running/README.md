# T81: Online-only scrapbooks with a sync program running, on Windows

With Documents moved to OneDrive, File > Open lists the scrapbooks and opens an online-only one, using a stand-in sync program. It works. One flaw: the window freezes while a slow project file downloads. Filed as B75. No product code changed.

## What I did

- Ran the unchanged debug build (x86_64-pc-windows-gnu) of this branch in the windows-vm, on Windows Server 2025 (build 26100).
- The VM has no graphics card. Microsoft's two DXC files sit beside the program, so the page renderer can draw.
- Moved Documents with `prep.py` from T44.
  - Documents is now `C:\Users\<user>\OneDrive\Documents`.
- Made three scrapbooks in `OneDrive\Documents\openscrap\Projects`.
  - Beach and Garden: a project file and two pictures each.
  - Wedding: a project file only.
- Made every file online-only, pictures too: attributes 0x400020 when made.
- The sync program was `provider.py`, in this folder. It is a stand-in using the Windows Cloud Files API, not the real OneDrive program.
  - It sets the download time per file, so I could test fast and slow downloads.
- Drove openscrap with `ui.py` from T42, folder `C:\t81`, no Vulkan settings.
  - The driver asks the window for an answer again and again, and logs the longest wait.
- Started openscrap with another scrapbook open, then pressed Ctrl+O.

## Results

- The Select A Scrapbook window lists all three. Listing downloads nothing.
- Garden at 2 s per download: opens, both pictures drawn. The window's longest wait was 1.9 s.
- Garden at 6 s per download: opens. The window's longest wait was 5.8 s.
  - The project file downloads while the window is frozen.
  - The pictures do not freeze it. They show grey until they arrive.
- A failed download: the Notice "The scrapbook could not be opened. ... project file: The version of the cloud file property store is not supported. (os error 375)". The open scrapbook stays.
  - The words come from the stand-in's status, not a real network failure.
- The results are also in `research/opening.md`, under "With a sync program running [seen T81]".

## What failed or misled

- The first stand-in lacked 4 bytes of padding in one structure. It sent no data, and the window gave no answer for over 30 s.
- With two pictures asked for at once, they arrived after 60 s.
  - Plain Python reading the same two files on disk showed the same delay, so the cause is not openscrap.
  - Keeping the data in memory and the log open fixed it. Why Windows stalls there is not known.
- Reading an online-only file over ssh fails at once (Invalid argument). Do it from the desktop session.
- windows-vm was stopped twice during the test, though T81 held the lock.
  - The container carries agent-runner labels from lumen's run in slot 1. agent-runner stops labelled containers when a session in that slot ends.
  - The lock does not prevent this. Work around it with short rounds and `docker start` again.
  - The real fix is making the container again without those labels. Not done: it belongs to another project.

## Why not the real OneDrive

- The VM has no saved Login for a Microsoft account, no OneDrive program and no stored credentials.
- Making an account is for a person.
- The work laptop was not contacted.

## VM state

- The Documents setting was put back.
- Removed: the sync folder registration, the OneDrive folder, the scheduled tasks and `C:\t81`.
- openscrap's `recent` file was put back as it was.
- The VM was stopped and the lock released.

## Filed

- B75: opening a project file that is slow to read freezes the window. Read it off the window's thread, show that it is opening, and let the person cancel.
  - Files: `src/app/save.rs`, `tests/app_open.rs`. Priority normal.

## Not verified

- The real OneDrive program, signed in and backing up Documents. This needs a Microsoft account. On the list to try by hand.
- Folders whose contents OneDrive has not listed yet.
- The exact Notice with a real network failure.
- Online-only thumbnails. The test scrapbooks had none.
- A Windows 10 or 11 desktop.
