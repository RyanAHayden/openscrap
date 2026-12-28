# B21: a refused delete says why, in plain words

## What changed

- When the trash refuses a delete, the Notice now says why. Example: "The scrapbook could not be sent to the Recycle Bin because another program is using it." On Mac and Linux the word is "Trash".
- New file `src/app/refusal.rs` turns the trash library's errors into words:
  - in use
  - not allowed
  - cannot be found or reached
  - no Recycle Bin for that place
  - too big
  - name too long
  - disk full
  - cancelled
- An unknown Windows code gives "because the system refused it (error 0x...)".
- The raw error goes to stderr (the terminal) only. The Notice does not show it.
- Deleting a theme in the Create New Scrapbook window used the same raw text. It now gets the same words. Decision: same cause, one line.
- `Open.trash` now returns the trash library's own error, not text. That lets the reason be told apart.

## Before the fix

The check FAILED on main's code, before the fix.

- New test `a_refused_delete_says_why_in_plain_words` in `tests/app_open.rs` fakes the refusal code -2144927704 (0x80270028).
- It failed with "assertion failed: shows(&h, "because another program is using it.")".

## After the fix

- The same test passes.
- Unit tests in `src/app/refusal.rs` cover the mapping.
- `a_read_only_install_gives_a_notice` in `tests/app_new_themes.rs` expected the old theme text. It was updated to the new words.
- On real Windows Server 2025 (windows-vm), another program held `Beach.sbm` open. Delete gave exactly: "The scrapbook could not be sent to the Recycle Bin because another program is using it."

## Not verified

- The other Windows reasons on real Windows. Only "in use" was seen on the VM.
- The codes for the other reasons come from the `windows` crate's constants. Some are covered by a unit test, not by a real refusal.
- macOS. From reading the code, the trash library gives no reason openscrap knows there, so the Notice says "because the system refused it", perhaps with an error number.
