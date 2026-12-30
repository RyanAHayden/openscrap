# T94: openscrap on a whole Windows PC with Intel, in a newer version

Task: T94. Run the check T92 skipped: start openscrap on a whole Windows PC with an Intel graphics card, in a version newer than 0.2.0. Does the App window appear?

Result: not answered. No code changed. The task waits for a release newer than 0.2.0.

## Why wait

- The newest tag is v0.2.0, and Cargo.toml says 0.2.0.
- 0.2.0 does not contain B78, the DirectX 12 fix. Git confirms it.
- GitHub's release list shows only 0.1.0 and its preview.
- Publishing 0.2.0 waits on the person (V2a). No newer release is in the plan.
- Nobody can run the check before a newer version is out, so asking now would not help.

## Machines

- Work laptop (Windows): ssh timed out 3 times from this machine and once via omarchy-desktop. Tailscale: offline, last seen 20 h ago. Intel graphics never confirmed.
- Steam Deck: not tried over ssh. Tailscale: offline for 3 days. Runs Linux.
- T490: ssh timed out once. Its name does not resolve from this machine.
  - T92 tried 3 set-ups with its whole card, all error 43.
  - A VM was not tried again.
  - Starting Windows directly on it would change its system (one encrypted Linux partition), so not tried.
- omarchy-desktop and this machine: Linux, AMD cards.
- windows-vm: no card.
- NAS: Linux server, not contacted.
- MacBook: off limits, not contacted.
- iOS simulator: not Windows.

## Next step

- Once a newer version is out, try the work laptop over ssh.
- If it is still off, ask the person to install that version from the releases page on any Windows PC with Intel graphics.
  - Ask them to say whether the App window appears.

## Not verified

- The check itself: it needs a real PC and a newer version.
- Whether the work laptop has an Intel card.
