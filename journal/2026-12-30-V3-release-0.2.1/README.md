# V3: openscrap 0.2.1

- The version is 0.2.1 in `Cargo.toml` and `Cargo.lock`.
- The release notes are in `notes.md` here. They become the message of the tag `v0.2.1`, as `docs/RELEASING.md` says.
- The tag is made on main once this branch has landed with its tests passed.

## Decisions

- 0.2.1, not 0.3.0: the project has no written rule for which number to raise, and T94 waits for exactly 0.2.1.
- 0.2.0 was never published (V2a). So the notes list everything new since 0.1.0, with V2a's notes taken in.
- No CHANGELOG. The project keeps none; the tag's message holds the notes.
- The updater (F102a1, F102a2) is left out of the notes: no window uses it yet.
- Dark Mode is left out of the notes: it is an extra, off by default.

## Not verified

- The release workflow and the release page: they run only after the tag is pushed.
- The notes were written from the journals and the commits. The features were not tried again by hand.
- The known problems are taken over from V2a's notes. HEIC and WebP are still not among the picture formats in `Cargo.toml`; sideways photos were not tried again.
