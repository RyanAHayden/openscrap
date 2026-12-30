# Machine setup

What the machine that runs the merge gate needs outside this repo.

## Rust's stable toolchain, with rustfmt and clippy

- **What:** rustup's `stable` toolchain, in `~/.rustup/toolchains/`. The default toolchain stays as it was.

  ```
  ~/.cargo/bin/rustup toolchain install stable --profile minimal --component rustfmt --component clippy
  ```

- **Why:** the gate (`test` in `runner.toml`) runs CI's format and clippy checks with
  `~/.cargo/bin/cargo +stable`. CI uses the newest stable Rust, so the gate uses the same channel.
- **Keep it fresh:** run `~/.cargo/bin/rustup update stable` when a new Rust comes out (about every six weeks).
  It keeps both components. Until then CI can report a new clippy warning that the gate does not.
- **Check it:** `~/.cargo/bin/cargo +stable fmt --version` and `~/.cargo/bin/cargo +stable clippy --version`
  each print a version.
- **Without it:** the gate fails after the tests, at the format check, and nothing merges.

## The Windows download

- **What:** `python3 tools/package_windows.py` writes two files in `target/package/`, with the same files in both:
  - `openscrap-VERSION-windows-x64.zip`, to unpack by hand. It holds `openscrap.exe`, `dxcompiler.dll`, `dxil.dll` and
    `licenses/DirectX Shader Compiler/`.
  - `openscrap-VERSION-windows-x64-setup.exe`, the installer made by `tools/windows_installer.nsi`.

  It publishes nothing. The release workflow runs it for a version tag: see [`RELEASING.md`](RELEASING.md).
- **Needs:**
  - Python 3.11 or newer.
  - Internet, the first time.
  - The MinGW-w64 linker, `x86_64-w64-mingw32-gcc`.
  - rustup's Windows target for the toolchain in use:

    ```
    ~/.cargo/bin/rustup target add x86_64-pc-windows-gnu
    ```

  - NSIS 3, for `makensis`. Put it on PATH, or set `MAKENSIS` to its path. On Debian, Ubuntu and in CI:

    ```
    sudo apt-get install nsis
    ```

  - Where there is no package, or no admin rights (as on the gate's machine): Debian's `nsis` (amd64) and
    `nsis-common` packages, both 3.11-1, from https://deb.debian.org/debian/pool/main/n/nsis/. Check each SHA-256 first:
    - `nsis_3.11-1_amd64.deb`: `e6eb6ffb70f0df09e95dedb2d2cf55ad3c2679f7c2ae357d0c00cc4c83178690`
    - `nsis-common_3.11-1_all.deb`: `103a3284c1a5356efa0aba90fdfc391c3cde8e7df8726377cef0f98471584047`
    - Unpack the data archive inside each `.deb` (`ar x`, then `tar -xf`) into `~/.local/opt/nsis-3.11`.
    - Make `~/.local/bin/makensis`. It sets `NSISDIR` to `~/.local/opt/nsis-3.11/usr/share/nsis` and runs
      `~/.local/opt/nsis-3.11/usr/bin/makensis "$@"`.
    - **Edit outside the repo:** the NSIS folder and `~/.local/bin/makensis`, on the gate's machine.
      - **Why:** that machine has no admin rights to install the package.
      - **Without it:** the script stops at once, before the build, and makes neither file. The merge gate does not
        need it.
  - The script uses `~/.cargo/bin/cargo` if it is there, else `cargo`. Set `CARGO` to choose another.
- **Why:** without a graphics card, Windows' software renderer crashes on shaders made by the old compiler. So openscrap
  refuses it and shows stand-ins, with the status bar message "Pictures cannot be drawn with this computer's graphics".
  With the two DLLs beside `openscrap.exe`, wgpu finds them by itself and pages are drawn. Details:
  `research/gui-stack.md`. Keep the files together when unpacking.
- **Installer:** the setup.exe installs for the current user only, so it needs no admin rights.
  - It goes in `%LOCALAPPDATA%\Programs\openscrap`. It adds a Start menu entry and an entry in Windows' app list.
  - It installs over an older version, in the same folder.
  - If openscrap is open, it stops with a message and changes nothing. A silent install exits with code 2 and changes
    nothing.
  - When Microsoft's DLLs are in the package, it shows `LICENSE-MS.txt` to accept first. `/S` installs silently and
    skips showing the terms.
  - Uninstall, from the app list or `uninstall.exe`, removes only the files the installer put there. The openscrap
    folder in Documents, the settings and the built-in content unpacked in `%LOCALAPPDATA%\openscrap` stay.
  - The installer is not signed, so Windows SmartScreen is expected to warn.
- **DXC:** Microsoft's DirectX Shader Compiler, version v1.10.2611, x64, from
  https://github.com/microsoft/DirectXShaderCompiler/releases/tag/v1.10.2611. The zip's SHA-256 is
  `c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113`, and the script checks it. The download is kept in
  `target/package/`. It never goes in git.
- **License:** the project's README says University of Illinois/NCSA (LLVM). Microsoft's zip has three license files,
  and does not say which one covers what: `LICENSE-LLVM.txt` (NCSA), `LICENCE-MIT.txt` (MIT) and `LICENSE-MS.txt`
  (Microsoft Software License Terms). So all three ship beside the DLLs, with `ThirdPartyNotices.txt`. `LICENSE-MS.txt`
  allows use on Windows only, and passing the files on with an application, under conditions. The list of files it
  names is not in the zip. The person who owns the project has accepted Microsoft's terms in `LICENSE-MS.txt` for
  `dxcompiler.dll` and `dxil.dll`.
- **Keep it fresh:** to move to a newer DXC, change `DXC_VERSION`, both addresses and both SHA-256 values in
  `tools/package_windows.py`. Compare the license files. Then repeat the check.
- **New file:** a new packaged file goes in `PACKAGED` in `tools/package_windows.py`, and in both lists in
  `tools/windows_installer.nsi`. `tests/windows_installer.rs` checks them. A file that a later version drops stays in
  the uninstall list.
- **Check it:** on a Windows PC or VM with no graphics card, unpack the zip and start `openscrap.exe --editor` with
  `WGPU_BACKEND=dx12` set. The status bar must say "Press F1 for Help".
  - For the installer, on the same kind of machine: run the setup.exe with `/S`. Then `openscrap.exe --version` in
    `%LOCALAPPDATA%\Programs\openscrap` must print the version. Uninstall from the app list. The documents folder and
    the settings must stay.
- **Without it:** there are no Windows files, neither the zip nor the setup.exe. Without NSIS the script stops before
  the build. Without the two DLLs, a PC with no graphics card shows stand-ins instead of pages.

## Checks on a Mac

- **What:** the `Mac check` workflow, in `.github/workflows/mac-check.yml`. It builds openscrap on GitHub's
  `macos-latest` runner and uses the real app. It keeps pictures as the artifact `mac-check`.
  - It is started by hand only.
  - Standard runners are free while the repo is public. If the repo goes private, they cost paid minutes, so do not
    start it then.
- **Start it:**

  ```
  gh workflow run mac-check.yml -f check=stock-photos
  ```

  - The workflow must be on `main` before it can be started.
  - After that, add `--ref BRANCH` to run a pushed branch's version of it.
  - If `gh` refuses because the active account is not the repo owner's, prefix that one command with GH_TOKEN from `gh auth token --user OWNER`. Do not switch accounts.
- **Find and wait for the run:**

  ```
  gh run list --workflow mac-check.yml --limit 1
  gh run watch RUN_ID --exit-status
  ```

  - A run that fails after about 15 minutes with "The job was not acquired by Runner" never started, because GitHub
    had no Mac free. Start it again.

- **Get the pictures:**

  ```
  gh run download RUN_ID --name mac-check --dir target/mac-check-RUN_ID
  ```

  `target/` is git-ignored.
- **The checks:**
  - `stock-photos`: Add a Photo, then the Stock Photos tab, then search for sunflower field.
    - Pictures: `stock-photos-1.png` (top of the results) and `stock-photos-2.png` (scrolled down).
    - It searches the real internet.
  - `same-photo-twice`: in a saved scrapbook with an empty page, add a 6000 x 4000 photo twice through
    Object > Photo (Command+1, then Return as OK). Then do the same with that photo made 400 MB longer, because
    comparing that takes far longer than any frame.
    - While each OK is handled, it asks the app for its windows (macOS accessibility) without a pause, and prints
      the longest wait in ms in the log. Cancel is timed twice, and the shorter counts. First the app is stopped on
      purpose for 500 ms, to show that the watch sees it.
    - An OK that takes longer than Cancel + 100 ms is tried again, up to 3 tries in all. It is red only when all
      tries are over, or when the scrapbook does not hold each photo exactly once.
    - Why: now and then one wait is 200 to 450 ms long, also at Cancel. Most likely GitHub's Mac stands still then
      (B72; not measured). The freeze the app had before B68 came back each time. One that comes only now and then
      passes: look at the waits in the log.
    - For another try of the first OK, the photo gets another name (e.g. `paddedagain.jpg`) and is copied again.
      Each name must be in the scrapbook exactly once.
    - After the app part it always runs the test `ok_with_the_same_large_photo_twice_does_not_hold_the_window_up`
      (tests/app_same_picture_twice.rs) in release. It times the frames itself (limit 16 ms).
    - Pictures: `plain-first.png`, `plain-second.png`, `padded-first.png`, `padded-second.png`. Pictures of further
      tries end in `-again` and `-third`, e.g. `padded-first-again.png`.
    - Start: `gh workflow run mac-check.yml -f check=same-photo-twice`. It uses a release build.
    - The check has run on a Mac. The version with tries has not run yet. It must be on `main` first.
  - `timing-tests`: runs only tests, one after the other, in a release build. The app is not started, and it makes
    no pictures.
    - The numbers are in the log of the "run the check" step. Each test prints how long its frames took and how long
      the slow work took.
    - The eleven tests check that no frame waits for slow work: OK in Page Settings with a large background, OK in
      Picture Properties with a large shape, the text windows with a large fill (tests/app_page_settings.rs,
      tests/app_picture_properties.rs, tests/app_text_properties.rs), reading a large dictionary
      (tests/app_spelling.rs), the first text window of a run (tests/app_first_text_window.rs), a large photo
      dropped in (tests/app_add_pictures.rs), OK with a large photo and Adjust to fit (tests/app_adjust_to_fit.rs),
      a double-click on a large photo, and on a text and an empty photo frame (tests/app_double_click.rs, two
      tests), the same large photo added twice (tests/app_same_picture_twice.rs), and pasting a large photo from
      another scrapbook (tests/app_paste_large_picture.rs).
    - All eleven run even when one fails. Red when any fails. The last line names the test files that failed.
    - On a Mac only real time counts, as the thread's own work is not told there (tests/took/mod.rs).
    - Start: `gh workflow run mac-check.yml -f check=timing-tests`.
    - First run 2026-12-30 (T79) was red: a double-click on a text took 46 ms, fixed in B74. The run of 2026-12-30 (T87), with B74, is green: all eleven passed, about 11 minutes once a Mac was free (16 with the wait).
  - `many-photos`: a release build. It saves `Heavy.sbm` with the ignored test `the_heavy_page_is_saved`
    (tests/speed.rs), then starts the app itself four times:
    - Heavy, twice (25 s each): 40 photos of 6000 x 4000 on one page.
    - Empty scrapbook (8 s).
    - Empty again, with the app stopped on purpose for 800 ms, to show that the watch sees a wait.
    - From when macOS says the App window is on the screen, it asks the app for its windows without a pause. Each
      start logs one line: the longest wait in ms, `window-after` (seconds from start to window), then each wait
      over 30 ms as `when:how long`.
    - Red when a wait is over 500 ms, or when openscrap ends by itself. No test stands in for it.
    - Pictures: `many-first.png`, `many-second.png`, `empty.png`, `empty-stopped.png`.
    - Start: `gh workflow run mac-check.yml -f check=many-photos`. First run 2026-12-29 (T76), about 10 minutes.
  - `one-test`: runs one test, named when it is started, 10 times in a debug build, as in the gate. The app is not
    started and it makes no pictures.
    - Why: a test that races something can pass once by luck. A test can also be tried on a Mac without adding a
      check for it first.
    - Red when any of the 10 fails, and when no test has that name. The last line says how many failed.
    - Start (test-file is the file in `tests/` without `.rs`):

      ```
      gh workflow run mac-check.yml -f check=one-test -f test-file=app_same_picture_twice \
        -f test-name=cancel_while_a_large_photo_is_copied_leaves_nothing
      ```
    - First run 2026-12-30 (T93): green. The cancel test passed 10 of 10, about 12 minutes once a Mac was free.
- **Reading the result:**
  - Green with the check's pictures: the real app ran.
  - `timing-tests` has no pictures. Green there means the eleven tests passed.
  - Green with a warning (`stock-photos` only): macOS did not allow clicks. The pictures in `drawn-by-the-test/`
    come from a test instead. `letters.png` in it has the Japanese title.
  - Red: the check did not get through in the app, or a wait was too long. `last-seen.png` shows the screen at
    the end. `drawn-by-the-test/` is there too if the test could run (`stock-photos` only; `same-photo-twice`
    and `many-photos` draw none). `many-photos` has no `last-seen.png`: its four pictures are the starts.
  - A person or agent still has to look at the pictures. The check does not judge them.
- **Add a check:**
  - Write a function, and add a line to `CHECKS` in `tools/mac_check.py`.
  - Add its name to `options` in the workflow.
  - A check of only tests: add a line to `ONLY_TESTS` in `tools/mac_check.py`, plus its name in the workflow's
    `options`.
  - A single test needs no new check. Start `one-test` with its file and name (see `one-test` under The checks).
- **Never run it on a Mac someone is using:** `tools/mac_check.py` moves the pointer and types.
- **First run:** 2026-12-28 (T56) on `macos-26-arm64`. Clicks are allowed, and the real app ran. It took about 3.5 minutes, plus the wait for a runner.

## Tests that open a window

- **What:** `tests/page_render_gpu_resize_race.rs`. It opens a real window for 10 s and resizes it each frame, while another thread draws.
  - The usual `cargo test` prints "skipped" for it.
- **Run it:**

  ```
  OPENSCRAP_WINDOW_TESTS=1 cargo test --test page_render_gpu_resize_race
  ```

- **With no screen, on Linux:** use a private headless sway.
  - Start it with `WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 sway -c FILE`.
  - Set `XDG_RUNTIME_DIR` to an empty folder with mode 700.
  - The config FILE says:
    - `xwayland disable`
    - `for_window [app_id=".*"] floating enable`
    - `exec` of the test, with `OPENSCRAP_WINDOW_TESTS=1` in its environment.
- **Result:** it fails when the window was not resized, or when the race never came.
- The gate does not run it. The gate has the unit test in `src/page_render/turns.rs`, which needs no window.
