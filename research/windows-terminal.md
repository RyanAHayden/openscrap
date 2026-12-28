# openscrap and the terminal on Windows

Task B49. The code is `src/terminal.rs` and the first lines of `src/main.rs`.

- openscrap is built as a program with windows of its own (`windows_subsystem`). So Windows opens no console window
  beside it. `tools/package_windows.py` stops if `openscrap.exe` is a console program.
- At start it connects to the terminal it was started from, if there is one. So `--version` and errors still print there.
- Output sent to a file or another program still goes there.
- Ctrl+C in that terminal is ignored. The terminal does not wait for openscrap, so the key is meant for something else,
  and it would end openscrap with unsaved changes.

## What is different from a console program

- The terminal shows its prompt at once, so what openscrap prints comes after the prompt.
- In PowerShell, `$v = & .\openscrap.exe --version` gives nothing, as PowerShell does not wait for such programs.
- A second, console program only for the terminal would avoid both. Not done: it is one more file to ship, for little.
