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

- **What:** `python3 tools/package_windows.py` writes `target/package/openscrap-VERSION-windows-x64.zip`. It holds
  `openscrap.exe`, `dxcompiler.dll`, `dxil.dll` and `licenses/DirectX Shader Compiler/`. It publishes nothing. There is
  no release workflow yet.
- **Needs:**
  - Python 3.11 or newer.
  - Internet, the first time.
  - The MinGW-w64 linker, `x86_64-w64-mingw32-gcc`.
  - rustup's Windows target for the toolchain in use:

    ```
    ~/.cargo/bin/rustup target add x86_64-pc-windows-gnu
    ```

  - The script uses `~/.cargo/bin/cargo` if it is there, else `cargo`. Set `CARGO` to choose another.
- **Why:** without a graphics card, Windows' software renderer crashes on shaders made by the old compiler. So openscrap
  refuses it and shows stand-ins, with the status bar message "Pictures cannot be drawn with this computer's graphics".
  With the two DLLs beside `openscrap.exe`, wgpu finds them by itself and pages are drawn. Details:
  `research/gui-stack.md`. Keep the files together when unpacking.
- **DXC:** Microsoft's DirectX Shader Compiler, version v1.10.2611, x64, from
  https://github.com/microsoft/DirectXShaderCompiler/releases/tag/v1.10.2611. The zip's SHA-256 is
  `c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113`, and the script checks it. The download is kept in
  `target/package/`. It never goes in git.
- **License:** the project's README says University of Illinois/NCSA (LLVM). Microsoft's zip has three license files,
  and does not say which one covers what: `LICENSE-LLVM.txt` (NCSA), `LICENCE-MIT.txt` (MIT) and `LICENSE-MS.txt`
  (Microsoft Software License Terms). So all three ship beside the DLLs, with `ThirdPartyNotices.txt`. `LICENSE-MS.txt`
  allows use on Windows only, and passing the files on with an application, under conditions. The list of files it
  names is not in the zip. Before the first public release, a person should read `LICENSE-MS.txt`.
- **Keep it fresh:** to move to a newer DXC, change `DXC_VERSION`, both addresses and both SHA-256 values in
  `tools/package_windows.py`. Compare the license files. Then repeat the check.
- **Check it:** on a Windows PC or VM with no graphics card, unpack the zip and start `openscrap.exe --editor` with
  `WGPU_BACKEND=dx12` set. The status bar must say "Press F1 for Help".
- **Without it:** there is no Windows zip. Without the two DLLs, a PC with no graphics card shows stand-ins instead of
  pages.
