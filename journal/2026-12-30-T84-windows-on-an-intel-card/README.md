# T84: windows on an Intel card

Task: run the check T76 skipped. Start openscrap on Windows with a real graphics card and open a scrapbook with many photos. The App window must not freeze.

Result: openscrap as shipped does not pass. It crashes at the start, before any window, on this card's Vulkan driver. With DirectX 12 forced (`WGPU_BACKEND=dx12`) the check passes. No product code changed. The crash is bug B78.

## Result on Windows

- Machine: T490 test bench, with a real Intel UHD Graphics 620.
- Windows 10 LTSC evaluation, in a throwaway VM (dockurr/windows, 6 GB, 6 processors).
- The VM got a slice of the real card, through GVT-g (`i915-GVTg_V5_4`).
- Intel's own Windows driver 31.0.101.2145, from Microsoft's update catalog. Checksum matched.
- The Intel monitor, 1024 x 768, was the only screen.
- So: real card and real Windows driver, but a shared slice, not a whole PC.
- Build: release Windows package from `tools/package_windows.py`, commit 735eb9e.
- Scrapbook: `Heavy.sbm`, 40 photos of 6000 x 4000.
- Watch script: T73's `window_windows.py`, unchanged, started by `run_in_vm.py`.

## Default start and Vulkan

- Default start: 2 of 2 crashed.
- `WGPU_BACKEND=vulkan`: 2 of 2 crashed.
- Exit code 3221225477 (0xC0000005, access violation).
- Windows' event log names `igvk64.dll` (Intel's Vulkan driver). Fault offsets 0x64ea82 and 0x630e71.
- `vulkaninfo --summary` works there and lists the card (Vulkan 1.3.215).
- Small reproduction with no window: `tests/window_first_frame.rs`, built for `x86_64-pc-windows-gnu`.
  - With `WGPU_BACKEND=dx12`: passes.
  - With `WGPU_BACKEND=vulkan`: crashes 2 of 2, at the same two offsets.

## DirectX 12 starts

- Four starts in all.
- Longest wait, always right when the App window appears:
  - 285 ms and 372 ms, each watched 25 s. Window after 6.77 s and 1.21 s. The 6.77 s was the first DirectX 12 start on this Windows.
  - 286 ms and 492 ms, each watched 60 s. Window after 1.57 s and 1.93 s.
- All other waits were 83 ms or less.
- The limit is 500 ms, same as T76 and B67. 492 ms is close to it.
- openscrap had Intel's DirectX files loaded: `igd12umd64.dll`, `igd12um64kbl.dll`, `igc64.dll`.
- `d3d10warp.dll` was loaded too. So this alone does not prove the card was used.
- The speed fits the card. After the first wait, no wait was over 83 ms. With the software renderer nearly every redraw took 0.4 to 1.1 s (T73, B67), on other machines.
- Pictures looked at:
  - After 25 s, photos were still arriving.
  - After 60 s, all 40 were there in both starts.
- The two embellishments show as file names, because their paths are from the build machine.

## What misled

- 25 s was too short for all photos. So each start was run again with 60 s.
- A wait for the word "error" in the build log matched a crate name.

## Machines tried

- Work laptop (Windows): offline for 14 h. ssh timed out from here and from omarchy-desktop.
- Steam Deck: timed out.
- omarchy-desktop: one AMD card. Its own screen uses it, so it cannot be lent to a VM.
- This machine: one AMD card, Linux.
- windows-vm: no card.
- MacBook: off limits, not contacted.
- NAS: not contacted. It is a Linux server in use (T76), not a place to load a graphics driver again.
- iOS simulator: not tried. It is not Windows.
- T490: needed its address and HostKeyAlias, because its name does not resolve here.

## How to do it again

- First check that lumen is not using the T490. Lumen runs a Windows VM there too.
- On the T490, make the folder `~/.local/share/openscrap-t84` with `storage/`, `oem/` and `vm.env`.
  - `vm.env` has two lines: `USERNAME=runner` and `PASSWORD=` with a random password. Mode 600.
  - `oem/` gets `install.bat`, `install.ps1` and a public ssh key as `key.pub`.
- Start Docker. Install Windows: the `docker run` of `vm-with-card.sh`, without the two vfio devices, `--ulimit` and `ARGUMENTS`. Took about 10 minutes. It is ready when `C:\OEM\ready.txt` is there. ssh is on the T490's own port 12222.
- In Windows, put these in `C:\t73`: the unpacked Windows package's files, `window_windows.py` (T73's journal), `run_in_vm.py`, `screens.py`, and the scrapbook with its `Resources`.
- Add the Intel driver: unpack its `.cab` with `expand -F:*`, then `pnputil /add-driver *.inf /install`.
- As root on the T490, run `share-card.sh on` with `systemd-run`. It loads the i915 driver again with `enable_gvt=1` and ends the desktop session. It lasts until restart.
- Run `vm-with-card.sh`. It stops the VM and starts it with the card slice.
- In Windows, run `screens.py` from a scheduled task with `/it` (it needs the visible session). It keeps the Intel monitor only.
- Run `run_in_vm.py SCRAPBOOK SECONDS [NAME=VALUE]`. Use 60 s, so all photos arrive.
- At the end: stop and remove the VM first, write 1 to the slice's `remove` file in `/sys/bus/mdev/devices/`, then run `share-card.sh off`. Stop Docker. Keep lumen's image and folder.

## Mistake

- Removing my image tag also deleted lumen's pinned dockurr/windows image.
- I pulled it back at once, by the same digest.

## Left as found

- The VM, its disk, my folder and the card sharing were removed.
- Docker was stopped, as before.
- The desktop session and Sunshine are running again.
- Lumen's VM disk was not touched.

## Not verified

- The crash on a whole Windows PC with an Intel card. It could be caused by the shared slice. It goes on the list to try by hand, as the only such PC, the work laptop, is offline.
- Other Intel driver versions.
- Which call crashes.
- Newer Intel, AMD and NVIDIA cards on Windows.
- Windows 11.
- A screen larger than 1024 x 768.
- Opening from the File menu.
- A person at a real screen.
