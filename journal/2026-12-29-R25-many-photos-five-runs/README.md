# R25: the Mac check many-photos after B70

openscrap never ended by itself in 6 green runs of many-photos on main (commit 6bf8645, which has the B70 fix). No bug was filed. No product code changed.

- Each run makes 4 starts:
  - 2 with Heavy.sbm (40 photos, 6000 x 4000).
  - 2 with an empty scrapbook. The last one is stopped on purpose to show the watch works.
- That makes 24 starts, 12 of them with photos.
- No wgpu error text appears in any log.
- Every longest wait is under the 500 ms limit.

Green runs (longest wait in ms: Heavy start 1 / Heavy start 2 / empty):

- 52670483005: 373.5 / 120.3 / 91.6
- 52670496670: 252.5 / 208.0 / 112.1
- 52670500993: 387.4 / 73.0 / 87.0
- 52670505406: 270.7 / 116.8 / 70.5
- 52680477213: 330.9 / 143.3 / 52.6
- 52680473868: 219.6 / 101.9 / 97.9

Runs that did not count:

- 4 runs never started: 52670492797, 52674369310, 52676405013, 52678449072.
- GitHub said "The job was not acquired by Runner of type hosted". No Mac was free, and no steps ran.
- They are not results. docs/SETUP.md says to start such a run again.

Other notes:

- The sixth green run (52680473868) is one more than asked. Two were started together, because three replacement runs in a row got no Mac.
- Each run was started with `gh workflow run mac-check.yml -f check=many-photos`.
- The repo owner's GH_TOKEN was set for that one command, as docs/SETUP.md says. The active account got HTTP 403.

What it shows:

- Before the fix, T76 saw 1 end in 4 starts with photos.
- Now 12 starts with photos and no end is a good sign. It is not proof. The earlier rate came from a single crash.

## Not verified

- Whether the race actually happened in any of these starts. The fix prints nothing (src/app/surface.rs), so a green run does not show that the fixed path ran. The proof of the fix stays B70's Linux window test.
- A Mac that is not GitHub's virtual one.
- The screenshots of these runs were not looked at.
