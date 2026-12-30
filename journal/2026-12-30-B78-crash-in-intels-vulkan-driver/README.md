# B78: crash in Intel's Vulkan driver

Task: B78. On Windows with an Intel UHD 620, openscrap crashed at the start, before any App window.

Result: on Windows, openscrap now uses DirectX 12 when a real card has it, and does not load Vulkan. The fix is in `src/app/device.rs`. The crash itself is in Intel's Vulkan driver, which our code cannot avoid.

## Test setup

- Same as T84: a throwaway Windows 10 LTSC VM on the T490, with a slice of the real card (GVT-g).
- Intel driver 31.0.101.2145, screen 1024 x 768.
- T84's scripts, unchanged. Only the names changed.
- Use rustup's cargo. The `cargo` first in PATH has no Windows target.

## Before the fix

The check failing on main (code of 126e0fd), with `WGPU_BACKEND` not set:

- `tests/window_first_frame.rs`, built for `x86_64-pc-windows-gnu`: 5 of 5 crashed with 0xC0000005.
  - The very first run, before these, drew its four frames and then ended with 0xC0000374 (damaged memory). So the driver does not always crash at the same place.
  - The test was changed first: it now makes its wgpu instance from `device::configuration()`, as eframe does. Before, it made its own, and would not have seen the fix. On main's code both allow the same graphics systems.
- Release app with `Heavy.sbm`: 2 of 2 starts showed no window (exit code 3221225477).
- Four plain runs gave no exit code, because of a mistake in my script. Not counted.

## Where it crashes

- gdb in the VM: 6 of 6 crashes had the same stack.
- The call is `vkCreateDescriptorPool`, for the first bind group layout, while the device is made.
- The fault is at offset 0x630e71 in `igvk64.dll`. T84's other offset (0x64ea82) was not seen under gdb.
- With Windows' page heap on, the driver used 0xc0c0c0c0 as an index. That is filler for memory nobody wrote yet.
- So the driver very likely reads its own uninitialised memory. No validation layer was run.

## The fix

- On Windows, with `WGPU_BACKEND` not set, openscrap first lists the DirectX 12 adapters.
- If one is a real card (not software) with wgpu's default limits, only DirectX 12 is allowed.
- Otherwise wgpu chooses as before. `WGPU_BACKEND` still wins.
- It covers all cards, not only Intel. An Intel-only rule would need a driver list.
- The rule is the pure function `prefers_directx`. Its tests are in `tests/app_device.rs`.
- `Gpu::headless` keeps wgpu's own choice. Only tests and the template maker use it.

## After the fix

With `WGPU_BACKEND` not set:

- Test program: 5 of 5 passed. With `WGPU_BACKEND=vulkan` it still crashed 2 of 2, so the setting wins.
- Release app with `Heavy.sbm`, 60 s each: 6 of 6 starts opened the App window.
  - Longest wait per start: 229 to 292 ms, always as the window appears. Limit 500 ms. Later waits 67 ms or less.
  - Intel's DirectX files were loaded. The Vulkan driver was not.
- Two more starts with `WGPU_BACKEND=dx12`: window after 1.00 and 0.98 s. With the fix: 1.99 and 1.21 s.
- With the Intel card disabled, 2 of 2 starts opened with the software renderer, after 3.3 to 3.7 s. The window then stood still for up to 3.8 s, as T73 saw on a computer with no card.
- The pictures of all 6 starts of 60 s were looked at: the page and its photos are there. The window reaches past the small screen, so its edge is cut off in some.
- Linux: both test files pass. fmt and clippy pass.

## What misled

- The `cargo` in PATH has no Windows target (see above).
- The T490's name does not resolve here. Its address with HostKeyAlias works.

## Left as found

- The VM, its folder and the card sharing were removed. Docker was stopped. The desktop session is back.
- The dockurr/windows image keeps an extra `latest` tag on purpose. Removing it deleted lumen's image in T84.

## Not verified

- A whole Windows PC with an Intel card. The slice could still play a part.
- Other Intel driver versions.
- AMD and NVIDIA cards on Windows. They now use DirectX 12 too.
- Windows 11.
- A PC with two cards.
- A card too old for DirectX 12. Only the software-only case ran on a machine. The small-limits case ran in a unit test only.
- Vulkan's validation layer.
- Clippy on the Windows-only lines. They compile, but the stable toolchain has no Windows target to lint them.
