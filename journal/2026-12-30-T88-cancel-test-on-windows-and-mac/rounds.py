"""Runs one test of a built test program over and over: alone, then several at a time. Used on Windows for T88.

python rounds.py PROGRAM TEST
"""

import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

ALONE_SECONDS = 15
BUSY_SECONDS = 35
AT_ONCE = 6


def once(program, test):
    began = time.monotonic()
    command = [program, test, "--exact", "--nocapture"]
    try:
        ran = subprocess.run(command, capture_output=True, text=True, errors="replace", timeout=90)
    except subprocess.TimeoutExpired:
        return False, 90.0, "no end after 90 s"
    said = ran.stdout + ran.stderr
    # A wrong name runs no test, and that is no pass.
    passed = ran.returncode == 0 and re.search(r"ok\. 1 passed", said) is not None
    return passed, time.monotonic() - began, said


def rounds(program, test, seconds, at_once):
    end = time.monotonic() + seconds

    def one_after_another(_):
        ran = []
        while time.monotonic() < end:
            ran.append(once(program, test))
        return ran

    with ThreadPoolExecutor(at_once) as pool:
        ran = [one for some in pool.map(one_after_another, range(at_once)) for one in some]
    failed = [said for passed, _, said in ran if not passed]
    times = [took for _, took, _ in ran]
    print(f"{at_once} at a time: {len(ran) - len(failed)} of {len(ran)} passed, "
          f"{min(times):.2f} to {max(times):.2f} s each", flush=True)
    for said in failed[:3]:
        print(said[-2000:], flush=True)
    return not failed


if __name__ == "__main__":
    os.environ["OPENSCRAP_REQUIRE_GPU"] = "1"
    program, test = sys.argv[1:]
    alone = rounds(program, test, ALONE_SECONDS, 1)
    busy = rounds(program, test, BUSY_SECONDS, AT_ONCE)
    sys.exit(0 if alone and busy else 1)
