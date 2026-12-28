# T52: Customize > Keyboard on macOS, not run

Not run on macOS. The check needs a person at a Mac, so the task ends blocked with a CONFIRM. No product code changed.

## What I did

- Looked for a Mac:
  - The MacBook Air is the only known Mac. It is off limits to agents (ACCESS.md on the desktop). Not contacted.
  - The Windows VM and the NAS are not Macs.
  - The desktop's iOS Simulator runs iPhone apps, not Mac windows.
  - The T490 is a Linux laptop. Its name did not resolve from here.
  - The Steam Deck and the work laptop did not answer ssh (timed out). The work laptop's OS was not checked.
  - GitHub's hosted Mac runners were not used. The repo is not public, so they can cost the owner paid minutes. Nobody approved that.
- Compile check: `cargo check --target aarch64-apple-darwin` passes on this branch (default toolchain, cargo 1.99.1).
  - So the Rust code type-checks for macOS.
  - The C code was not compiled. Nothing was linked or run.
- Read winit 0.30.13 (src/platform_impl/macos). Not run.
  - view.rs: keyDown queues a KeyboardInput event unless an input method took the key. insertText commits only with marked text and a non-control character. So by reading, Control+J reaches the app.
  - menu.rs: the default Mac menu claims only H and Q (Hide, Hide Others, Quit). So by reading, Command+J is free.
  - This is an inference from reading the code.
- The rules were already run by T50 on Linux, in the real window, with egui told it is on a Mac. They are held by tests/app_customize_mac.rs.
- Next step: a person at a Mac runs the steps in the T52 ask. It can be done in the same sitting as T47 (the Finder drag, also waiting for a Mac).

## What failed or misled

- The `+stable` toolchain has no Mac target. The default toolchain worked.
- aws-lc-sys (C code for TLS) needs a C compiler for macOS. The Linux cc refuses `-arch`. It passed with CC_aarch64_apple_darwin, CXX_aarch64_apple_darwin and AR_aarch64_apple_darwin set to /usr/bin/true.
- The app still writes Command as "Ctrl+" on a Mac. Known, filed as B34. The ask tells the person so.

## Not verified

- The check itself on macOS. It needs a person at a Mac. The only known Mac is off limits.
- Linking and starting the app on macOS, including the C code.
- Whether the work laptop is a Mac. It did not answer.
- A Mac shortcut or tool the person set up themselves that already takes Command+J.
