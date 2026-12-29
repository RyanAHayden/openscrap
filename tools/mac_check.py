#!/usr/bin/env python3
"""Check openscrap on a Mac with no person at it: use the real app, and keep pictures of its window.

.github/workflows/mac-check.yml runs it on a Mac of GitHub's, after `cargo build`. The pictures go to
target/mac-check/. How to start that and get them: docs/SETUP.md.

It moves the pointer and types, so do not run it on a Mac that someone is using.

Where that does not work, it runs a test that draws the same thing, for its pictures. The check then passes
only if the reason is that macOS does not let it click.
"""

import argparse
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

import mac_same_photo

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "target"
PICTURES = TARGET / "mac-check"
SCREEN = TARGET / "mac_screen"


class Failed(Exception):
    """The check cannot go on."""


class Refused(Failed):
    """macOS does not let this program click and type."""


class Screen:
    """The Mac's screen, with the app on it."""

    def __init__(self, app: subprocess.Popen):
        self.app = app

    def do(self, *words) -> str:
        command = [str(SCREEN), *map(str, words)]
        return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout.strip()

    def picture(self, name: str) -> Path:
        file = PICTURES / f"{name}.png"
        subprocess.run(["screencapture", "-x", str(file)], check=True)
        return file

    def wait_for(self, *texts: str, seconds: float = 60) -> tuple[str, str]:
        """Where the first of these texts to be on the screen is."""
        end = time.monotonic() + seconds
        while True:
            if self.app.poll() is not None:
                raise Failed(f"openscrap ended by itself, with exit code {self.app.returncode}")
            now = self.picture("last-seen")
            for text in texts:
                if at := self.do("find", now, text):
                    x, y = at.split()
                    return x, y
            if time.monotonic() > end:
                raise Failed(f"not on the screen after {seconds:.0f} seconds: {' or '.join(texts)}")
            time.sleep(1)


def stock_photos(screen: Screen) -> None:
    """Add a Photo > Stock Photos: search for sunflower field. Some titles are Japanese."""
    screen.do("key", "1", "command")
    try:
        tab = screen.wait_for("Stock Photos", seconds=30)
    except Failed as why:
        if screen.app.poll() is None and screen.do("allowed") == "no":
            raise Refused("macOS does not let this program click and type") from why
        raise
    screen.do("click", *tab)
    # The tab's own words: it is open, and its search box has the keyboard.
    screen.wait_for("free to use")
    screen.do("type", "sunflower field")
    screen.do("key", "return")
    # One line under the photos, "20 found. Click one to ...": either half of it will do.
    x, y = screen.wait_for("Click one to", "found.", seconds=120)
    # The small photos come after the titles.
    time.sleep(15)
    screen.picture("stock-photos-1")
    # The words are under the list. This is more than the first 20 photos need to get to their end.
    screen.do("scroll", x, float(y) - 150, 600)
    time.sleep(5)
    screen.picture("stock-photos-2")


# Each check: what it does in the app, and the test that draws the same when that does not work: its
# file, its name and the folder in target/tmp its pictures go to. The workflow's list has the same names.
# Checks that time the app are in RELEASE.
CHECKS = {
    "stock-photos": (
        stock_photos,
        ("stock_photo_search", "the_tab_is_drawn", "stock-photo-search-shots"),
    ),
    "same-photo-twice": (mac_same_photo.check, mac_same_photo.TEST),
}
# These use a release build, and always run their test too: it times the frames themselves.
RELEASE = {"same-photo-twice"}
# What the app opens in a check; the sample page in the others.
OPENS = {"same-photo-twice": mac_same_photo.scrapbook}


def in_the_app(name: str) -> None:
    check, _ = CHECKS[name]
    source = ROOT / "tools" / "mac_screen.swift"
    subprocess.run(["swiftc", str(source), "-o", str(SCREEN)], check=True)
    build = TARGET / ("release" if name in RELEASE else "debug")
    opens = [str(OPENS[name]())] if name in OPENS else []
    app = subprocess.Popen([str(build / "openscrap"), "--editor", *opens])
    screen = Screen(app)
    try:
        print("Allowed to click and type, says macOS:", screen.do("allowed"), flush=True)
        # What the status bar says, with and without graphics. A click there only makes the window active.
        screen.do("click", *screen.wait_for("Press F1 for Help", "Pictures cannot be drawn"))
        check(screen)
    finally:
        app.terminate()
        try:
            app.wait(20)
        except subprocess.TimeoutExpired:
            app.kill()


def in_a_test(check: str) -> None:
    file, name, folder = CHECKS[check][1]
    release = ["--release"] if check in RELEASE else []
    command = ["cargo", "test", "--locked", *release, "--test", file, name, "--", "--exact", "--nocapture"]
    # Without a graphics card the test must fail, not pass with no pictures.
    subprocess.run(command, cwd=ROOT, check=True, env=os.environ | {"OPENSCRAP_REQUIRE_GPU": "1"})
    if folder:
        shutil.copytree(TARGET / "tmp" / folder, PICTURES / "drawn-by-the-test", dirs_exist_ok=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("check", choices=CHECKS)
    check = parser.parse_args().check
    PICTURES.mkdir(parents=True, exist_ok=True)
    try:
        in_the_app(check)
    except Refused as why:
        print(f"::warning::{why}. The pictures are drawn by a test, not by the app's window.", flush=True)
        in_a_test(check)
    except (Failed, RuntimeError, subprocess.CalledProcessError) as why:
        print(f"::error::{why}. last-seen.png shows the screen, if it could be pictured.", flush=True)
        in_a_test(check)
        return 1
    else:
        if check in RELEASE:
            in_a_test(check)
    return 0


if __name__ == "__main__":
    sys.exit(main())
