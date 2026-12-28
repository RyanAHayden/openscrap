# T47: drop a picture on the page, on a Mac

The drag was not run on a Mac. No product code changed. B24 has landed, so T47 is no longer waiting on it. It now ends blocked: a person does the drag (CONFIRM).

Second session: the Mac check is ready. The drag itself is still not run.

## First session, before B24 landed: what was done

- Read, not run: winit 0.30.13's macOS code (src/platform_impl/macos/window_delegate.rs).
  - draggingEntered and performDragOperation send only the file path. No position.
  - There is no draggingUpdated handler.
  - Pointer moves come only from ordinary mouse events (view.rs, mouse_motion).
  - egui forgets the pointer's place when the pointer leaves the window (PointerGone).
- Looked at B24's unfinished work, read-only, in its worktree. It adds src/app/drop/macos.rs, which asks macOS where the pointer is when the files arrive.

## What follows from that

- Inference, from reading code only: src/app/drop.rs waits 0.3 s for a pointer move, then uses the last known place.
  - With a still mouse, that place is old, or there is none.
  - With no place, the picture goes to the page's top-left corner.
  - So the check would probably fail on today's build.
- A person testing before B24 lands would waste their time.

## Machines not used

- The MacBook Air is the only Mac. It is off limits to agents (the desktop's ACCESS.md). It was not contacted.
- The other ssh hosts are Linux or Windows.
- The desktop's iOS simulator is not macOS and has no Finder.
- GitHub's macOS runners were not used. A branch may not be pushed before `done`, and the project's CI runs on Ubuntu only.

## Second session: what was done

- B24 is on main. It adds src/app/drop/macos.rs: when files arrive, openscrap asks macOS where the pointer is, instead of using the last pointer move.
- `cargo check --target aarch64-apple-darwin` passes on this branch (rustc 1.101.0, 1m04s).
  - The Mac target was not in the shared toolchain. A private toolchain was installed in the session's scratch folder. The shared toolchain was not changed.
  - cargo check only type-checks. Nothing was linked or run.
- Read, not run: the place is converted from the window's bottom-left to winit's view.
  - winit's view is flipped (view.rs, isFlipped returns true), so y counts down from the top as egui wants.
  - winit's performDragOperation still sends only file paths.
  - By reading, a still-mouse drop should now land right.
- Weak spot, by reading: the place is asked for when the app handles the drop, about one frame later, not at the drop itself. A mouse that moves on quickly could put the picture slightly off. That is why the second try below asks for a moving mouse.
- The Mac was not contacted. No product code changed.
- Ask the person with CONFIRM, and give these steps:
  - Get the newest openscrap on the Mac and start it on the sample page with `cargo run -- --editor`.
  - Drag a picture from Finder onto the middle of the page. Let go, and keep the mouse still.
  - Choose OK.
  - Expect the picture's top-left corner where they let go.
- A second try worth asking for: move the mouse on right after letting go. Same result expected.

## Not verified

- The drop on a Mac, with a still mouse and with a moving mouse. This needs a person at a Mac.
- A Retina screen, two screens, and a zoomed interface on a Mac.
- The app was not linked or started for macOS here. cargo check only type-checks.
- That the drop lands right on a Mac. The fix is from reading code only.
- That the build before B24 misplaced it. This was also from reading code only, in the first session.
