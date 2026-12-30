# T92: openscrap on a whole Windows PC with an Intel card

Task: T92. Run the check T84 skipped: start openscrap on a whole Windows PC with an Intel graphics card. Does the App window appear?

Result: not answered. No such PC could be reached. Giving the test VM the T490's whole Intel card failed: Intel's Windows driver showed error 43. No product code changed.

- B78 already fixed the crash T84 found (DirectX 12 instead of Vulkan).
- B78 was checked only with a shared slice of the card: 6 of 6 starts opened the App window.

## Why try

- T84 and B78 used a shared slice of the card (GVT-g).
- The card sits alone in its IOMMU group, so a VM can take all of it (VFIO).
- This was the closest to a whole PC, without changing the T490's own system.

## Test setup

- Machine: T490, Intel UHD 620 (8086:3ea0), lid closed.
- VM: throwaway Windows 10 LTSC evaluation, dockurr/windows, QEMU 11.1.1.
  - Old-BIOS mode, because its SeaBIOS firmware sets up the card's memory.
  - 6 GB memory, 6 processors.
- Intel driver 31.0.101.2145.
- openscrap: Windows package from `tools/package_windows.py` at commit 2babe7a, which has B78.
- Test file: Heavy.sbm, a Project file.
- Intel's OpRegion was on in every try.

## What was tried, in order

1. Whole card in slot 4, beside the VM's fake display card.
   - Windows said status OK for the card. DirectX listed only the fake card, and it was the only attached screen.
   - App window appeared 2 of 2 starts, after 9.12 s and 3.78 s (25 s each).
   - Drawn in software: d3d10warp.dll loaded, Intel's DirectX files did not. igvk64.dll loaded too and did not crash.
   - Longest waits 2711 ms and 3469 ms, then about 1 s again and again, as T73 saw with no card.
   - This does not answer the check, because the card did not draw.
2. No fake display card: the VM shut down at once at boot.
   - Guess: the Intel card has no video BIOS.
3. Fake display card back, restart: Intel card error 43 (CM_PROB_FAILED_POST_START).
   - Same with the fake card on, and with it switched off inside Windows.
4. Slot 2 plus x-igd-gms=2 (64 MB, the real card's own setting): error 43.
   - This is what `vm.sh` does now.
   - x-igd-lpc=on is refused on the q35 machine type.
5. Machine type pc (i440fx), slot 2, x-igd-gms=2, x-igd-lpc=on, fake card moved to slot 0x13: error 43.
   - Not kept as a script.
- Each of the 4 Windows starts with the card wrote a WATCHDOG dump (a graphics card that stopped answering).
- The dumps were not opened. Cause not known.

## What misled

- The first Windows install hung 25 minutes at a dialog. The image's unattended answers make a GPT disk, and old-BIOS mode refuses it. `old_bios_answers.py` fixes this.
- The wait only polled ssh. A wait that also watched the disk and whether the container had exited would have stopped early.
- The first "status OK" was too early to trust. Check DirectX's own list with `only-intel.ps1` (dxdiag).
- One edit of `vm.sh` was made with a python heredoc, not the edit tools.

## Other machines

- Work laptop (Windows): ssh timed out at start and end. Tailscale says offline for about 18 h.
- Steam Deck: timed out (Linux anyway).
- omarchy-desktop and this machine: AMD, Linux.
- windows-vm: no card.
- MacBook: off limits, not contacted.
- NAS: Linux server in use, not contacted.
- iOS simulator: not Windows.
- Starting Windows directly on the T490 was not tried. Its disk is one encrypted Linux partition, so that would change its system.

## Files in this folder

- `whole-card.sh`: turns the card on or off (run as root on the T490).
- `vm.sh`: starts the VM, plain or with the card.
- `old_bios_answers.py`, `prepare.ps1`, `card.ps1`, `only-intel.ps1`: VM setup and checks.
- Reused unchanged from T84: `install.bat`, `install.ps1`, `run_in_vm.py`, `screens.py`.
- Reused unchanged from T73: `window_windows.py`.

## Left as found

- The VM's disk, its working folder and its logs were removed.
- The card is back with Linux (i915), and the desktop session is back.
- Docker was stopped.
- lumen's image and VM disk were not touched.
- The extra `latest` image tag is kept on purpose (see B78).

## What would answer it

- A person turns on the work laptop, or any Windows PC with Intel graphics, and starts openscrap built with B78.
  - Version 0.2.0 does not have B78. It needs a newer release, or a package from `tools/package_windows.py`.
- Or the laptop comes online and an agent does it over ssh.

## Not verified

- The check itself: a whole Windows PC with an Intel card. It needs a real device.
- Why the driver fails with the whole card.
- Whether error 43 comes from the closed lid or the missing screen (guess).
- Windows 11, newer Intel cards, and AMD and NVIDIA cards on Windows.
