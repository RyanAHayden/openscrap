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
- Spec review fixes: an unreadable settings file or a non-UTF-8 `OPENSCRAP_FEATURES` was silently dropped;
  now `Extras::from_file_and_env` reports them in `Extras::problems()` (4 more tests, 13 in all, incl. a real
  file on disk). An empty `HOME` no longer gives a relative path. The accent's doc no longer claims, unchecked,
  that the original never uses it. Kept as is: lines with another key (e.g. a typo `extra =`) are not reported,
  since other settings will share the file; several `extras =` lines add up (now documented); AGENTS.md says
  an extra's element shows only when `highlight` is `Some`, so one call both gates and styles it.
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
- `Extras::for_user()` and `settings_path()` themselves: they read the process's environment and the user's
  home, so tests call `from_file_and_env` with a scratch file instead.
- Showing `unknown()` and `problems()` to the user: there is no UI yet to show them in.
- Windows settings path: no Windows run here.
