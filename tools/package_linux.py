#!/usr/bin/env python3
"""Makes the Linux download, target/package/openscrap-VERSION-linux-x64.tar.gz.

    python3 tools/package_linux.py
    python3 tools/package_linux.py --list   only prints the names of the packaged files

It holds the program, which has the built-in content inside it, the project's texts, and the licence notices of what
is built into the program (tools/library_notices.py). The program needs the
system's fontconfig, and a glibc at least as new as the one it was built with: the release workflow builds it on an
older Ubuntu for that reason. See docs/RELEASING.md.
"""

import io
import json
import os
import subprocess
import sys
import tarfile
from pathlib import Path

import library_notices

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target/package"
# Named, so that a build is x64 or fails.
TARGET = "x86_64-unknown-linux-gnu"
# Beside the program, those that are there.
TEXTS = ["README.md", "LICENSE"]


def packaged():
    """The names of every file in the package."""
    return ["openscrap", *(text for text in TEXTS if (ROOT / text).exists()), library_notices.NAME]


def main():
    if sys.argv[1:] == ["--list"]:
        print("\n".join(packaged()))
        return
    if sys.argv[1:]:
        raise SystemExit(__doc__)
    rustup = Path.home() / ".cargo/bin/cargo"
    cargo = os.environ.get("CARGO") or (str(rustup) if rustup.exists() else "cargo")
    asked = [cargo, "metadata", "--no-deps", "--format-version", "1"]
    told = json.loads(subprocess.run(asked, cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout)
    version = next(package["version"] for package in told["packages"] if package["name"] == "openscrap")

    # Before the long build: it stops when a library has no licence text.
    notices = library_notices.notices().encode()

    folder = ROOT / "target"
    command = [cargo, "build", "--release", "--locked", "--bin", "openscrap", "--target", TARGET]
    # Tells the program that it may be updated with the next download: src/update/download.rs.
    marked = {**os.environ, "OPENSCRAP_PACKAGED": "1"}
    subprocess.run([*command, "--target-dir", str(folder)], cwd=ROOT, check=True, env=marked)
    program = folder / TARGET / "release/openscrap"
    answer = subprocess.run([program, "--version"], check=True, stdout=subprocess.PIPE, text=True).stdout
    if version not in answer:
        raise SystemExit(f"the program says {answer!r}, not version {version}")

    name = f"openscrap-{version}-linux-x64"
    OUT.mkdir(parents=True, exist_ok=True)
    package = OUT / f"{name}.tar.gz"

    def nobody(entry):
        """Leaves out who built it."""
        entry.uid = entry.gid = 0
        entry.uname = entry.gname = ""
        return entry

    with tarfile.open(package, "w:gz") as out:
        # By the same list as --list prints.
        for file in packaged():
            if file == library_notices.NAME:
                entry = tarfile.TarInfo(f"{name}/{file}")
                entry.size = len(notices)
                entry.mode = 0o644
                entry.mtime = int(program.stat().st_mtime)
                out.addfile(entry, io.BytesIO(notices))
            else:
                out.add(program if file == "openscrap" else ROOT / file, f"{name}/{file}", filter=nobody)
    print(f"{package.stat().st_size:>12,}  {package.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
