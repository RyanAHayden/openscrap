# B43b: Stock Photo Search waits for a busy service (plan only)

No code was changed and the bug was not reproduced here. The session reached its size limit with B42, so the build is a task of its own: B43b1.

## Worked out

- One wait of 60 s for the whole search. Each service in turn is asked again for the first 8 s of it, then the next one is asked once.
- When all are busy, Commons is asked until the 60 s are over. If Commons is refused for long or broken, Openverse is.
- Load More waits the full time on its own service.
- The window side is the same as in `src/app/clipart_search.rs`.
- The steps and the check are in the text of B43b1.

## Not verified

- All of it: nothing was built or run. B43b1 reproduces the bug first, then fixes it.
