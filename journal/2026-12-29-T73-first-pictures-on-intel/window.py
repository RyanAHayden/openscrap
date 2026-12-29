"""T73: starts the real openscrap in a headless weston and measures how long its window stands still.

The kernel traces the app's first thread, the App window's own: when it waits for something to do
(epoll) and when it locks a file (flock). A stretch between two of its waits is time in which the
window answers nobody. Needs sudo for the trace. Run on the machine to check:

    python3 window.py LABEL FOLDER OPENSCRAP SCRAPBOOK [--empty] [--held SECONDS] [--seconds S]

FOLDER     for everything this makes: the driver's saved shaders, a home folder, logs and a picture
--empty    begin with no saved shaders, as on the first start ever
--held     lock the driver's files, as another program would, from when the window is first seen
"""

import argparse
import fcntl
import os
import re
import shutil
import subprocess
import threading
import time
from pathlib import Path

TRACE = "/sys/kernel/tracing/instances/t73"
CALLS = ["epoll_wait", "epoll_pwait", "epoll_pwait2", "flock"]
LINE = re.compile(r"\s(\d+\.\d+): sys_(\w+?)(?:\(| ->)")

p = argparse.ArgumentParser()
p.add_argument("label")
p.add_argument("folder", type=Path)
p.add_argument("app")
p.add_argument("scrapbook")
p.add_argument("--empty", action="store_true")
p.add_argument("--held", type=float, default=0)
p.add_argument("--seconds", type=float, default=15)
o = p.parse_args()


def root(script):
    return subprocess.run(["sudo", "-n", "sh", "-c", script], check=True, capture_output=True, text=True).stdout


def lock_all(folder, seconds):
    files = [open(f, "rb") for f in folder.rglob("*") if f.is_file()]
    for f in files:
        fcntl.flock(f, fcntl.LOCK_EX)
    print(f"  {len(files)} files of the driver locked for {seconds} s")
    time.sleep(seconds)
    for f in files:
        f.close()


folder = o.folder.resolve()
shaders, home, run = folder / "shaders", folder / "home", folder / "run"
if o.empty and shaders.exists():
    shutil.rmtree(shaders)
for made in (shaders, home, run):
    made.mkdir(parents=True, exist_ok=True)
run.chmod(0o700)
env = {
    **os.environ,
    "XDG_RUNTIME_DIR": str(run),
    "HOME": str(home),
    "MESA_SHADER_CACHE_DIR": str(shaders),
    "WAYLAND_DISPLAY": "t73",
}
for name in ("DISPLAY", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME"):
    env.pop(name, None)

weston = subprocess.Popen(
    ["weston", "--backend=headless", "--renderer=gl", "--socket=t73", "--width=1920", "--height=1080",
     "--idle-time=0", "--debug", f"--log={folder}/weston.log"],
    env={k: v for k, v in env.items() if k != "WAYLAND_DISPLAY"},
    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
)
app = None
try:
    end = time.monotonic() + 15
    while not (run / "t73").exists():
        assert time.monotonic() < end and weston.poll() is None, "weston did not start"
        time.sleep(0.05)
    # The shell becomes openscrap once the trace of its thread is on.
    app = subprocess.Popen(
        ["sh", "-c", 'read go; exec "$@"', "sh", o.app, "--editor", o.scrapbook],
        env={**env, "WAYLAND_DEBUG": "client"}, stdin=subprocess.PIPE, stderr=subprocess.PIPE,
    )
    events = "; ".join(
        f"echo 'common_pid == {app.pid}' > events/syscalls/sys_{way}_{call}/filter; "
        f"echo 1 > events/syscalls/sys_{way}_{call}/enable"
        for call in CALLS for way in ("enter", "exit")
    )
    root(f"mkdir -p {TRACE} && cd {TRACE} && echo mono > trace_clock && echo 16384 > buffer_size_kb; {events}; echo 1 > tracing_on")

    seen, pictures, early, main = threading.Event(), [], [], []

    def listen():
        with open(folder / f"{o.label}-app.log", "wb") as log:
            for line in app.stderr:
                if len(early) < 6000:
                    early.append(f"{time.monotonic() - began:.3f} ".encode() + line)
                # The title bar's surfaces get pictures sooner, but none is shown before the window's own.
                if made := re.search(rb"get_xdg_surface\(new id \S+, (wl_surface#\d+)\)", line):
                    main.append(made[1] + b".attach(wl_buffer")
                if main and main[0] in line:
                    pictures.append(time.monotonic())
                    seen.set()
                elif b"wl_" not in line and b"xdg_" not in line and b"zwp_" not in line and b"wp_" not in line:
                    log.write(line)

    threading.Thread(target=listen, daemon=True).start()
    began = time.monotonic()
    app.stdin.write(b"go\n")
    app.stdin.close()
    assert seen.wait(60), "no window"
    if o.held:
        threading.Thread(target=lock_all, args=(shaders, o.held), daemon=True).start()
    time.sleep(o.seconds)
    assert app.poll() is None, f"openscrap ended: {app.returncode}"
    stopped = time.monotonic()
    trace = root(f"cat {TRACE}/trace")
    subprocess.run(["weston-screenshooter"], env=env, cwd=folder, timeout=30, capture_output=True)
finally:
    for process in (app, weston):
        if process and process.poll() is None:
            process.terminate()
            process.wait(20)
    root(f"[ ! -d {TRACE} ] || {{ echo 0 > {TRACE}/tracing_on; rmdir {TRACE}; }}")

(folder / f"{o.label}-start.log").write_bytes(b"".join(early))
first = pictures[0]
busy, waits, locks, since = [], 0, [], began
for line in trace.splitlines():
    if not (found := LINE.search(line)):
        continue
    at, call = float(found[1]), found[2]
    entered = "->" not in line
    if call.startswith("epoll"):
        if entered:
            waits += 1
            if since is not None:
                busy.append((since, at - since))
            since = None
        else:
            since = at
    elif entered:
        locks.append(at)
if since is not None:
    busy.append((since, stopped - since))
# Of a stretch that began before the window was seen, what comes after that.
after = [(max(at - first, 0), min(took, at + took - first)) for at, took in busy if at + took > first]
print(f"{o.label}: window seen {first - began:.2f} s after the start; {len(pictures)} pictures of it; {waits} waits")
print(f"  before it is seen: longest stretch {max(min(t, first - a) for a, t in busy if a <= first) * 1000:.0f} ms, "
      f"{sum(at <= first for at in locks)} locks")
print(f"  after: longest stretch {max((t for _, t in after), default=0) * 1000:.1f} ms, "
      f"{sum(at > first for at in locks)} locks")
print("  over 16 ms (s after it is seen, ms):", [(round(a, 2), round(t * 1000)) for a, t in after if t > 0.016])
