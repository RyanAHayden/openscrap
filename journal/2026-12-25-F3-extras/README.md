# F3: Extras (feature switches beyond the original)

- `src/features.rs` (new): the one list of extras, `Extra::ALL`, each with a name and short description.
  Seeded with `remove-background` and `clipart-search`, entries only, nothing implemented.
- `Extras`: the set turned on. All off by default.
  - `Extras::from_sources(settings_text, env_value)` reads both; they add up.
  - `Extras::for_user()` reads the real settings file and `OPENSCRAP_FEATURES`.
  - Unknown names go in `Extras::unknown()` with where they came from (settings line, or the env var).
    Their message lists the known extras.
  - `Extras::highlight(extra)`: the one helper the UI calls. `Some(Highlight)` (accent outline, width, badge
    "Extra") while on, `None` while off.
- `AGENTS.md`: new section "Extras", saying every UI element an extra adds goes through `highlight`.
- `tests/features.rs`: 9 tests: all off by default, env and settings each turn one on, both add up,
  case/space tolerance, comments, unknown names reported with source, highlight only when on.
- Decisions the brief left open:
  - No settings file existed yet. Chose `$XDG_CONFIG_HOME/openscrap/settings` (else `~/.config/...`,
    `%APPDATA%\openscrap\settings` on Windows), plain `key = value` lines with `#` comments, key `extras`.
    Std only, no TOML crate. A later settings task can switch format; the parse is in one function.
  - Extras are an enum, not strings, so code cannot ask about an extra that does not exist.
  - Names match ignoring case and spaces; a typo is still reported, never guessed.
  - Accent colour magenta `#d02fc8`, chosen as a colour unlike the original's UI. Not checked against the
    original's screens.

## Not verified

- The accent colour against the original's UI colours: no UI is built yet, and R4's notes do not list colours.
- `Extras::for_user()` and `settings_path()` against a real settings file on disk: tests use
  `from_sources` so they never touch the process's environment or the user's home.
- Windows settings path: no Windows run here.
