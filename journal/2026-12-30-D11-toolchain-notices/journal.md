# D11: notices of the Rust standard library and the MinGW-w64 runtime

## Done
- `tools/toolchain_notices.py` adds both to LIBRARY-LICENSES.txt.
- Rust: read from the building compiler's `share/doc/rust/COPYRIGHT-library.html`. Only the crates that are in the
  installed standard library are listed.
- MinGW-w64: runtime and winpthreads texts kept in `tools/library_licences/mingw-w64/`.
- A test in `tests/library_notices.rs` finds both.

## What failed
- Rust's page leaves out crates that are built in: 1.99.1 lacks adler2, miniz_oxide, object and addr2line; 1.101.0
  lacks addr2line. Their texts are kept in `tools/library_licences/rust-std/` (addr2line's from its repository, the
  others from the downloaded crates). The script fails when a crate has neither.
- The review found that compiler_builtins (with its maths code from musl) had no notice of its own: its
  LICENSE.txt, from its repository, is now kept there too.

## Checked
- `cargo test --test library_notices` with 1.99.1; the script also run with 1.101.0 (stable).

## Not verified
- That CI's freshly installed stable toolchain has the notice page: not run there. The script stops with a message
  if it does not.
- That the Windows program links winpthreads: no Windows build was made. Its notice is included either way.
- Which versions of the MinGW-w64 files CI's Ubuntu builds with: the kept texts are those of 14.0.0.
