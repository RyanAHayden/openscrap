"""tools/mac_check.py's check `same-photo-twice`: one large photo is added twice to a saved scrapbook, and
the app's window must go on answering after each OK. It prints how long it did not.
"""

import os
import shutil
import signal
import struct
import subprocess
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BOOK = ROOT / "target" / "same-photo-twice"
PHOTOS = Path.home() / "Pictures"
# This draws no pictures to keep.
TEST = ("app_same_picture_twice", "ok_with_the_same_large_photo_twice_does_not_hold_the_window_up", None)
# A camera's photo, and one so long that comparing it takes far longer than any frame.
LONG = {"plain": 0, "padded": 400_000_000}
# Now and then one wait is 200 to 450 ms long, also at Cancel and seconds after a small photo was added. It is
# most likely GitHub's Mac that stands still then (B72; not measured). The freezes the app had came back each
# time, so an OK is slow only when it is in all of these tries. Each has words for its file's name that are
# easy to find on the screen.
TRIES = ["", "again", "third"]
# How much longer than Cancel an OK may take, in ms.
MORE = 100


def make_photos() -> None:
    """6000 x 4000 with noise, so that the file is as long as a camera's."""
    wide, high = 6000, 4000
    # 80 levels of brightness.
    levels = bytes(100 + i * 80 // 256 for i in range(256))
    size = wide * high * 3
    bmp = ROOT / "target" / "noise.bmp"
    with open(bmp, "wb") as file:
        file.write(struct.pack("<2sIHHI", b"BM", 54 + size, 0, 0, 54))
        file.write(struct.pack("<IiiHHIIiiII", 40, wide, high, 1, 24, 0, size, 2835, 2835, 0, 0))
        file.write(os.urandom(size).translate(levels))
    PHOTOS.mkdir(exist_ok=True)
    for name, more in LONG.items():
        photo = PHOTOS / f"{name}.jpg"
        made = ["sips", "-s", "format", "jpeg", "-s", "formatOptions", "90", str(bmp), "--out", str(photo)]
        subprocess.run(made, check=True, stdout=subprocess.DEVNULL)
        with open(photo, "ab") as file:
            # After the picture's end, where readers of JPEG files stop.
            file.write(os.urandom(more))
        print(f"{photo.name}: {photo.stat().st_size} bytes", flush=True)


def scrapbook() -> Path:
    """A saved scrapbook with an empty page."""
    make_photos()
    shutil.rmtree(BOOK, ignore_errors=True)
    BOOK.mkdir(parents=True)
    return Path(shutil.copy(ROOT / "tests" / "fixtures" / "project" / "blank.sbm", BOOK / "blank.sbm"))


def check(screen) -> None:
    def watch(what: str, seconds: float, *key: str) -> float:
        said = screen.do("watch", screen.app.pid, seconds, *key)
        print(f"{what}: longest wait in ms, and those over 30: {said}", flush=True)
        return float(said.split()[0])

    def pick(name: str) -> None:
        screen.do("key", "1", "command")
        screen.do("click", *screen.wait_for(f"{name}.jpg"))
        time.sleep(1)
        screen.do("key", "return")
        screen.wait_for("Photo Properties")
        # Until the preview has read it.
        time.sleep(8)

    watch("nothing pressed", 3)
    # The app is stopped for half a second: the watch must see that.
    stop = threading.Timer(1, lambda: screen.app.send_signal(signal.SIGSTOP))
    go_on = threading.Timer(1.5, lambda: screen.app.send_signal(signal.SIGCONT))
    stop.start(), go_on.start()
    seen = watch("stopped on purpose for 500 ms", 3)
    if seen < 400:
        raise RuntimeError("the watch does not see a window that stands still")
    slow, added = [], []
    for name in LONG:
        cancels = []
        for _ in range(2):
            pick(name)
            cancels.append(watch(f"{name}, Cancel", 5, "escape"))
        # A stall in one of them must not let a slow OK pass.
        cancel = min(cancels)
        for time_ in ("first", "second"):
            tries = []
            for again in TRIES:
                photo = name
                if time_ == "second":
                    # The app knows its own copy of a file until that is touched: now it has to compare.
                    os.utime(PHOTOS / f"{name}.jpg")
                elif again:
                    # The scrapbook has the photo now. By another name it is copied again.
                    photo = name + again
                    (PHOTOS / f"{photo}.jpg").unlink(missing_ok=True)
                    os.link(PHOTOS / f"{name}.jpg", PHOTOS / f"{photo}.jpg")
                if time_ == "first":
                    added.append(f"{photo}.jpg")
                pick(photo)
                tries.append(watch(f"{photo}, OK the {time_} time, try {len(tries) + 1}", 10, "return"))
                screen.picture(f"{name}-{time_}{again and '-' + again}")
                if tries[-1] <= cancel + MORE:
                    break
            if min(tries) > cancel + MORE:
                slow.append(f"{name}, the {time_} time: {tries} ms, Cancel {cancel} ms")
    copies = sorted(file.name for file in BOOK.rglob("*.jpg"))
    print("In the scrapbook:", copies, flush=True)
    if copies != sorted(added):
        raise RuntimeError(f"each photo should be in the scrapbook once: {copies}, not {sorted(added)}")
    if slow:
        raise RuntimeError(f"the window stood still at OK: {slow}")
