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
