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

import mac_many_photos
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
# Only tests, in a release build, each alone: their file and name. The app is not started.
TIMING_TESTS = [
    ("app_page_settings", "ok_with_a_large_background_does_not_hold_the_window_up"),
    ("app_picture_properties", "ok_with_a_large_shape_does_not_hold_the_window_up"),
    ("app_text_properties", "ok_with_a_large_fill_does_not_hold_the_window_up"),
    ("app_spelling", "a_large_dictionary_is_read_beside_the_window"),
    ("app_first_text_window", "the_first_text_window_opens_at_once"),
    ("app_add_pictures", "a_large_dropped_picture_does_not_hold_the_window_up"),
    ("app_adjust_to_fit", "ok_with_a_large_photo_does_not_hold_the_window_up"),
    ("app_double_click", "a_large_photo_opens_at_once"),
    ("app_double_click", "a_text_and_an_empty_photo_frame_open_at_once"),
    ("app_same_picture_twice", "ok_with_the_same_large_photo_twice_does_not_hold_the_window_up"),
    ("app_paste_large_picture", "pasting_a_large_photo_from_another_scrapbook_does_not_hold_the_window_up"),
]
ONLY_TESTS = {"timing-tests": TIMING_TESTS}
# One test, named by the person who starts it. A debug build, as in the gate, and several times: a test that
# races something can pass once by luck.
ONE_TEST = "one-test"
ONE_TEST_TIMES = 10
# These start the app themselves, in a release build.
FROM_THE_START = {"many-photos": mac_many_photos.check}
# What the app opens in a check; the sample page in the others.
OPENS = {"same-photo-twice": mac_same_photo.scrapbook}


def build_screen() -> None:
    source = ROOT / "tools" / "mac_screen.swift"
    subprocess.run(["swiftc", str(source), "-o", str(SCREEN)], check=True)


def from_the_start(check) -> int:
    """A check that starts the app itself, to watch it from its first moment. No test stands in for it."""
    PICTURES.mkdir(parents=True, exist_ok=True)
    try:
        build_screen()
        check(Screen)
    except (RuntimeError, subprocess.CalledProcessError) as why:
        print(f"::error::{why}", flush=True)
        return 1
    return 0


def in_the_app(name: str) -> None:
    check, _ = CHECKS[name]
    build_screen()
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


def run_test(file: str, name: str, release: bool) -> None:
    build = ["--release"] if release else []
    command = ["cargo", "test", "--locked", *build, "--test", file, name, "--", "--exact", "--nocapture"]
    # Without a graphics card the test must fail, not pass with no pictures.
    subprocess.run(command, cwd=ROOT, check=True, env=os.environ | {"OPENSCRAP_REQUIRE_GPU": "1"})


def in_a_test(check: str) -> None:
    file, name, folder = CHECKS[check][1]
    run_test(file, name, check in RELEASE)
    if folder:
        shutil.copytree(TARGET / "tmp" / folder, PICTURES / "drawn-by-the-test", dirs_exist_ok=True)


def only_tests(check: str) -> int:
    """Each test runs, also after one that failed."""
    failed = []
    for file, name in ONLY_TESTS[check]:
        print(f"== {file}: {name}", flush=True)
        try:
            run_test(file, name, release=True)
        except subprocess.CalledProcessError:
            failed.append(file)
    if failed:
        print(f"::error::Failed: {', '.join(failed)}", flush=True)
    return 1 if failed else 0


def one_test(file: str, name: str) -> int:
    """The same test over and over, also after a time it failed."""
    # A name that no test has would run nothing, and pass.
    command = ["cargo", "test", "--locked", "--test", file, name, "--", "--exact", "--list"]
    listed = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, text=True)
    if f"{name}: test" not in listed.stdout.splitlines():
        print(f"::error::No test {name} in {file}, or it does not build", flush=True)
        return 1
    failed = 0
    for time_ in range(1, ONE_TEST_TIMES + 1):
        print(f"== {file}: {name}, {time_} of {ONE_TEST_TIMES}", flush=True)
        try:
            run_test(file, name, release=False)
        except subprocess.CalledProcessError:
            failed += 1
    print(f"{'::error::' if failed else ''}Failed {failed} of {ONE_TEST_TIMES} times", flush=True)
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("check", choices=[*CHECKS, *ONLY_TESTS, *FROM_THE_START, ONE_TEST])
    parser.add_argument("--test", nargs=2, metavar=("FILE", "NAME"), help=f"the test {ONE_TEST} runs")
    args = parser.parse_args()
    check = args.check
    if (check == ONE_TEST) != (args.test is not None):
        parser.error(f"--test goes with {ONE_TEST}, and only with it")
    if check == ONE_TEST:
        return one_test(*args.test)
    if check in ONLY_TESTS:
        return only_tests(check)
    if check in FROM_THE_START:
        return from_the_start(FROM_THE_START[check])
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
