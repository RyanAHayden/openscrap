"""tools/mac_check.py's check `many-photos`: the app is started with a scrapbook of 40 large photos, and its
window must go on answering from the moment it is on the screen. It prints how long it did not.
"""

import os
import shutil
import signal
import subprocess
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEAVY = ROOT / "target" / "tmp" / "speed" / "Heavy.sbm"
EMPTY = ROOT / "target" / "many-photos" / "blank.sbm"
# A wait longer than this is a window that stands still.
LIMIT_MS = 500


def make_scrapbooks() -> None:
    """The one of tests/speed.rs, 40 photos of 6000 x 4000 on one page, and an empty one."""
    test = ["--test", "speed", "the_heavy_page_is_saved", "--", "--exact", "--ignored"]
    subprocess.run(["cargo", "test", "--locked", "--release", *test], cwd=ROOT, check=True)
    if not HEAVY.is_file():
        raise RuntimeError(f"the test did not save {HEAVY}")
    EMPTY.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(ROOT / "tests" / "fixtures" / "project" / "blank.sbm", EMPTY)


def watch_opening(app: subprocess.Popen, seconds: float) -> str | None:
    """What the watch says of the app's window. None when the app ended by itself meanwhile."""
    command = [str(ROOT / "target" / "mac_screen"), "opening", str(app.pid), str(seconds)]
    watch = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
    while watch.poll() is None:
        # The watch would go on waiting for an answer.
        if app.poll() is not None:
            watch.kill()
        time.sleep(0.2)
    said = watch.communicate()[0].strip()
    if app.poll() is not None:
        return None
    if watch.returncode != 0:
        raise RuntimeError("the watch of the window failed")
    return said


def check(new_screen) -> None:
    """`new_screen` gives the screen for a program that was started."""
    make_scrapbooks()
    # The first start of openscrap on this Mac comes first: nothing of it is saved by the driver yet.
    # Last, the same with the app stopped on purpose, to show that the watch sees a wait.
    starts = [
        ("many-first", HEAVY, 25, False),
        ("many-second", HEAVY, 25, False),
        ("empty", EMPTY, 8, False),
        ("empty-stopped", EMPTY, 8, True),
    ]
    wrong = []
    for name, scrapbook, seconds, stopped in starts:
        app = subprocess.Popen([str(ROOT / "target" / "release" / "openscrap"), "--editor", str(scrapbook)])
        screen = new_screen(app)
        try:
            if stopped:
                # Well after the window is there: an empty scrapbook is open by then.
                threading.Timer(5, lambda: os.kill(app.pid, signal.SIGSTOP)).start()
                threading.Timer(5.8, lambda: os.kill(app.pid, signal.SIGCONT)).start()
            said = watch_opening(app, seconds)
            screen.picture(name)
            if said is None:
                print(f"{name}: openscrap ended by itself, with exit code {app.returncode}", flush=True)
                wrong.append(f"{name}: openscrap ended by itself")
                continue
            print(f"{name}: {said}", flush=True)
            longest = float(said.split()[0])
            if stopped and longest < 700:
                raise RuntimeError("the watch does not see a window that stands still")
            if not stopped and longest > LIMIT_MS:
                wrong.append(f"{name}: the window stood still for {longest} ms, more than {LIMIT_MS}")
        finally:
            app.terminate()
            try:
                app.wait(20)
            except subprocess.TimeoutExpired:
                app.kill()
                app.wait()
        time.sleep(2)
    if wrong:
        raise RuntimeError("; ".join(wrong))
