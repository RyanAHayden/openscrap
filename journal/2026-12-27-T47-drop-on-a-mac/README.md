# T47: drop a picture on the page, on a Mac

The drag was not run on a Mac. No product code changed. T47 waits for B24, then a person does the drag.

## What I did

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

## When T47 reopens

- Confirm B24 landed with its macOS part.
- Run `cargo check --target aarch64-apple-darwin`.
- Ask the person with CONFIRM, and give these steps:
  - Get the newest openscrap on the Mac and start it with `cargo run`.
  - Open or make a scrapbook.
  - Drag a picture from Finder onto the middle of the page. Let go, and keep the mouse still.
  - Choose OK.
  - Expect the picture's top-left corner where they let go.
- A second try worth asking for: move the mouse on right after letting go. Same result expected.

## Not verified

- The drop on a Mac. This needs a person at a Mac, after B24.
- That today's build really misplaces it. This is from reading code only.
- B24's macOS code. It is unfinished, and T47 did not build or run it.
