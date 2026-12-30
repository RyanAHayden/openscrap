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
- The redraw speed fits the card, not the software renderer.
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
- T490: needed its address and HostKeyAlias, because its name does not resolve here.

## How to do it again

- Run `share-card.sh on`. It loads the i915 driver again with `enable_gvt=1`. It ends the T490's desktop session. It lasts until restart.
- Put `install.bat` and `install.ps1` in the container's /oem folder, with the public ssh key as `key.pub`.
- Run `vm-with-card.sh`. It starts the VM with the card slice.
- In Windows:
  - `pnputil /add-driver` for the Intel driver.
  - `screens.py`. It keeps the Intel monitor only.
  - `run_in_vm.py SCRAPBOOK SECONDS [NAME=VALUE]`.
- Run `share-card.sh off` at the end.
- First check that lumen is not using the T490. Lumen runs a Windows VM there too.

## Mistake

- Removing my image tag also deleted lumen's pinned dockurr/windows image.
- I pulled it back at once, by the same digest.

## Left as found

- The VM, its disk, my folder and the card sharing were removed.
- Docker was stopped, as before.
- The desktop session and Sunshine are running again.
- Lumen's VM disk was not touched.

## Not verified

- The crash on a whole Windows PC with an Intel card. It could be caused by the shared slice.
- Other Intel driver versions.
- Which call crashes.
- Newer Intel, AMD and NVIDIA cards on Windows.
- Windows 11.
- A screen larger than 1024 x 768.
- Opening from the File menu.
- A person at a real screen.
