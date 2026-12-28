#!/usr/bin/env python3
"""Makes the Linux download, target/package/openscrap-VERSION-linux-x64.tar.gz.

    python3 tools/package_linux.py

It holds the program, which has the built-in content inside it, and the project's texts. The program needs the
system's fontconfig, and a glibc at least as new as the one it was built with: the release workflow builds it on an
older Ubuntu for that reason. See docs/RELEASING.md.
"""

import json
import os
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target/package"
# Named, so that a build is x64 or fails.
TARGET = "x86_64-unknown-linux-gnu"
# Beside the program, those that are there.
TEXTS = ["README.md", "LICENSE"]


def main():
    if sys.argv[1:]:
        raise SystemExit(__doc__)
    rustup = Path.home() / ".cargo/bin/cargo"
    cargo = os.environ.get("CARGO") or (str(rustup) if rustup.exists() else "cargo")
    asked = [cargo, "metadata", "--no-deps", "--format-version", "1"]
    told = json.loads(subprocess.run(asked, cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout)
    version = next(package["version"] for package in told["packages"] if package["name"] == "openscrap")

    folder = ROOT / "target"
    command = [cargo, "build", "--release", "--locked", "--bin", "openscrap", "--target", TARGET]
    subprocess.run([*command, "--target-dir", str(folder)], cwd=ROOT, check=True)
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
        out.add(program, f"{name}/openscrap", filter=nobody)
        for text in TEXTS:
            if (ROOT / text).exists():
                out.add(ROOT / text, f"{name}/{text}", filter=nobody)
    print(f"{package.stat().st_size:>12,}  {package.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
