# B44a1: full speed run and debug builds

Result:

- The 200-frame release run is recorded.
- Debug builds now have optimised libraries and lightly optimised own code.
- A heavy page opens in 6 s instead of 61 s in a debug build.

Numbers and columns are in [research/performance.md](../../research/performance.md).

## Reproduced

- Before: on main's code, `cargo test --test speed -- --ignored --nocapture the_speed` in a debug build FAILED. It failed in all three kinds, twice each.
  - The message: "Dropped TexturesDelta with 1 unapplied deltas".
  - It comes from epaint 0.38.1, textures.rs:337. It is a check that only runs in debug builds.
  - So B44a's debug comparison could not have been run on today's code.
- After: `tests/speed.rs` clears the texture updates once they are handled, as the other tests do. The same command passes in all three kinds.
- Slow debug build, on main's profile: page whole after 61.3 s.
- With the new profile: 6.0 s.

## What I did

- Ran the 200-frame release run: 7 of 7 passed, 107 s, one test at a time.
- Ran the debug comparison: three kinds, two runs each, `the_speed` only, with `OPENSCRAP_SPEED_FRAMES=1`.
- Set the profile in `Cargo.toml`:
  - `[profile.dev]` at optimisation level 1, for our code.
  - `[profile.dev.package."*"]` at level 3, for libraries.
- Fixed `tests/speed.rs` as above.
- Made the large-photo tests use the full 6000 x 4000 photo in every build. The six files are app_add_pictures, app_adjust_to_fit, app_page_settings, app_paste_large_picture, app_picture_properties and app_text_properties.

## What failed or misled

- The first debug runs all crashed, with the TexturesDelta message above. So the speed runs were repeated in the same target folders after the fix.
- With the faster build, tests that compare a frame with reading a photo became shaky.
  - They used a smaller photo (2400 x 1600) in debug builds. Reading it took only 10 to 17 ms.
  - `app_adjust_to_fit` failed 1 of 2 suite runs, and 1 of 25 repeats, with libraries only. With the pick it passed 25 of 25.
  - `app_page_settings` failed 2 of 10 with the pick.
- The six files above now use 6000 x 4000 in every build. Reading takes about 0.8 to 1 s.
  - In debug builds a frame fails when it takes a quarter of that, about 220 ms. So reading the photo on the window's thread still fails them, but a shorter hitch does not. The release limits did not change.
- After the change: 60 of 60 passed (10 each, 6 at a time). All 115 test programs passed in one full run.
- `app_same_picture_twice` was left alone. It does not compare times in debug builds.

## Not verified

- An idle machine. The load was 9 to 28.
- Windows and macOS debug builds, and how much longer CI's first uncached build takes.
- Stepping through our code in a debugger at level 1. Some variables may be optimised away.
- That generic library code is why level 1 helps. This is inferred, not measured.
- Why one rebuild took 15.4 s.
- Clean builds were timed once each.
- The app in a real window. The frames are drawn into a texture.
