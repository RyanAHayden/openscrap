"""Plays waits measured on GitHub's Mac to the check same-photo-twice, with no Mac and no app.

python3 replay.py FOLDER_OF_mac_same_photo.py
"""

import importlib
import os
import sys
import tempfile
import time
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
check = importlib.import_module("mac_same_photo")
time.sleep = lambda _: None


class Screen:
    """Each OK adds the picked photo to the scrapbook once, as the app does."""

    app = SimpleNamespace(pid=0, send_signal=lambda _: None)

    def __init__(self, waits):
        self.waits, self.picked, self.count = waits, None, {}

    def wait_for(self, text):
        if text.endswith(".jpg"):
            assert (check.PHOTOS / text).is_file(), text
            self.picked = text
        return "0", "0"

    def picture(self, _):
        pass

    def do(self, what, *words):
        if what != "watch":
            return ""
        if len(words) == 2:
            return "500 asked:1"
        name = "padded" if self.picked.startswith("padded") else "plain"
        if words[2] == "escape":
            step = "cancel"
        else:
            to = check.BOOK / self.picked
            # Another name of the same photo is a first time again.
            step = "second" if to.exists() else "first"
            to.touch()
        waits = self.waits[name, step]
        at = self.count[name, step] = self.count.get((name, step), -1) + 1
        return f"{waits[min(at, len(waits) - 1)]} asked:1"


def says(waits) -> str:
    with tempfile.TemporaryDirectory() as folder:
        check.PHOTOS, check.BOOK = Path(folder, "photos"), Path(folder, "book")
        check.PHOTOS.mkdir(), check.BOOK.mkdir()
        for name in check.LONG:
            Path(check.PHOTOS, f"{name}.jpg").touch()
        out, sys.stdout = sys.stdout, open(os.devnull, "w")
        try:
            check.check(Screen(waits))
            return "green"
        except RuntimeError as why:
            return f"RED: {why}"
        finally:
            sys.stdout = out


def waits(plain, padded):
    steps = ("cancel", "first", "second")
    return {(name, step): of for name, all_ in (("plain", plain), ("padded", padded)) for step, of in zip(steps, all_)}


# The last number of a list is what each later try takes.
STALLS = waits(([17], [92], [102]), ([35], [427, 19], [193, 28]))
FREEZE = waits(([36], [116], [99]), ([24], [1018, 962], [37]))
HIDDEN = waits(([214, 17], [92], [26]), ([45], [19], [28]))
HIDDEN["plain", "first"] = [250]
print("stalls that do not come back (run 52652453281), should be green:", says(STALLS))
print("the freeze before B68 (T71), should be red:", says(FREEZE))
print("250 ms at each OK, one stalled Cancel of 214 ms, should be red:", says(HIDDEN))
