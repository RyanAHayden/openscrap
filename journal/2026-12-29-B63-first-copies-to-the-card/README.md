# B63: the first copies to the card no longer hold the App window up

Reported: the App window can stand still 0.1 to 2.5 s the first time a picture is drawn. Seen in B60 in a test, not measured in the app.

## Why B44b's check missed it

- The test is tests/app_double_click.rs.
- It takes the best of five tries.
- It uses the machine's shader folder, already filled.
- Nothing else held the driver's files.
- The wait only shows when the disk is slow or another program has the files locked.
- The picture was already on the page before the timing started.

## Measured in the real app first

- Release build, headless weston.
- The 60-object page of tests/speed.rs.
- Two runs: an empty shader folder, then a filled one.
- A small preloaded library, temporary. It logged each lock of the driver's files, with its thread.
- Result on main:
  - Most locking happens in the App window's first frame, before it is on screen.
    - 600 to 800 locks in the page's first drawing.
    - As many in egui's first paint.
  - Later page frames lock too.
    - Two frames near the 35th to 40th: 200 locks each.
    - The locks were in Queue::write_buffer and Queue::submit, under Gpu::render_over. This is the stack B60 saw.
- No stall was seen in these runs. Nobody else held the files.
- Each frame there took a few ms.

## Reproduced before the fix

- New test: tests/page_render_gpu_first_upload.rs, `nothing_waits_for_the_drivers_files_after_the_first_frame`.
- Run on main's drawing code, before the fix.
- It is a process of its own, with an empty shader folder.
- After the App window's first frame, another file handle locks all the driver's files (152) for up to 8 s (30 s in the final test).
- Then it draws:
  - a photo,
  - a larger photo with a shadow,
  - a thumbnail,
  - 80 texts, one by one,
  - a zoom.
- It FAILED on main's code:
  - Release: "a frame or a thumbnail waited for the driver: 7.954982164s".
  - Debug: 6.48 s.
- In a run with only the thumbnail's part fixed, a page frame waited 7.95 s. So both kinds are real.

## Cause

- Mesa's AMD driver makes shaders of its own for copies and clears.
  - About 50 of them.
  - Chosen by the number of bytes, the bytes left over of 16, and where within 256 the copy starts.
- It also makes one shader for reading a picture back (thumbnails, previews).
- It makes each one the first time it is needed. It locks its files while doing so.
- It holds a lock for the whole graphics device meanwhile.

## Fix

- New file: src/page_render/first_copies.rs.
- It does each kind of copy once, in Editor::attach_gpu, before the App window is on screen.

## Why not beside the App window, as the task wanted

- Tried and failed.
- The driver holds one lock per device while it makes such a shader.
- So egui's own uploads on the App window's thread waited 1.5 s all the same.
- The stack showed egui's update_buffers waiting inside the driver, while the other thread was in flock.
- So it is done before the App window is seen.

## Tried and failed too

- Only a read back: page frames still waited.
- A list of sizes alone: the starting places matter as well.
- Buffers starting at 4096 only.

## Check that the list is complete

- After the fix, 20,000 random writes and 20,000 random clears were run.
- They were 4 bytes to 70 KB each.
- The driver locked its files 0 times.

## After the fix

- The test passes.
- Longest frame, release:
  - 21 to 32 ms, a large photo coming in.
  - The thumbnail: 9 to 10 ms.
- In the real app: no lock at all after the first frame.
  - Checked with an empty folder and with a filled one, 4 runs.

## Cost

- Start of the program: 113 to 135 ms longer the first time ever (empty folder).
- 11 to 20 ms longer after that.

## Spec review

- The task wanted it beside the App window. It is not, for the reason above.
- The test could miss a wait near the end, and never checked that there were files to lock. Fixed: the files stay locked until all is drawn (30 s at most), so a frame that waits at all waits for the rest of that. With Mesa's AMD driver the test fails when it finds no files.

## Not verified

- Other drivers and cards: NVIDIA, Intel, Windows, Mac.
  - The list was found on this machine's AMD Radeon 8060S with Mesa 26.3.1.
  - Other drivers may choose by other sizes.
- A stall in the real app was never seen. Only the locks that cause it were.
- Before the App window is on screen, a wait is still possible. The App window then comes later.
- Not tried by a person on a real screen.
