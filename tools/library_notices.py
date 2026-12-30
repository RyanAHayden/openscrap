#!/usr/bin/env python3
"""Writes the licence notices of everything built into openscrap that others wrote: one text file for the downloads.

    python3 tools/library_notices.py [FILE]     FILE is target/package/LIBRARY-LICENSES.txt when left out

The libraries are those Cargo.lock names for the Windows and the Linux build, the code in src/cutout, and what the
compiler builds in (toolchain_notices.py).
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

import toolchain_notices

ROOT = Path(__file__).resolve().parent.parent
NAME = "LIBRARY-LICENSES.txt"
TARGETS = ["x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu"]
# The files of a library that go in: its licence texts and notices, and those of fonts it carries, in any of its
# folders that is built in.
NOTICE_FILE = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicense|third.party)|-license\.txt$|^[ou]fl\.txt$", re.I)
# A library must have one of these in its top folder. For one published without, tools/library_licences/ keeps the
# texts from its repository, in the folder named here.
LICENCE_FILE = re.compile(r"(licen[cs]e|copying|unlicense)", re.IGNORECASE)
KEPT = ROOT / "tools/library_licences"
KEPT_FROM = {
    "github.com/AccessKit/accesskit": "accesskit",
    "github.com/DoumanAsh/clipboard-win": "clipboard-win",
    "github.com/emilk/egui": "egui",
    "github.com/aclysma/profiling": "profiling",
    "github.com/gfx-rs/rspirv": "rspirv",
    "github.com/nical/rust_debug": "rust_debug",
}
# Folders of a library that are only for its own tests. spellbook's vendor/ holds dictionaries to test with.
NOT_BUILT_IN = {"tests", "benches", "examples", "target"}
ONLY_TESTS = {"spellbook": "vendor"}


def libraries(manifest):
    """The libraries built into the program for either target, by name and version."""
    rustup = Path.home() / ".cargo/bin/cargo"
    cargo = os.environ.get("CARGO") or (str(rustup) if rustup.exists() else "cargo")
    found = {}
    for target in TARGETS:
        asked = [cargo, "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
        answer = subprocess.run([*asked, "--manifest-path", str(manifest)], check=True, stdout=subprocess.PIPE)
        told = json.loads(answer.stdout)
        packages = {package["id"]: package for package in told["packages"]}
        nodes = {node["id"]: node for node in told["resolve"]["nodes"]}
        todo = [told["resolve"]["root"]]
        seen = set(todo)
        while todo:
            for dependency in nodes[todo.pop()]["deps"]:
                package = packages[dependency["pkg"]]
                # Not what only builds or tests openscrap, nor macros: their code runs while it is compiled.
                built_in = any(kind["kind"] is None for kind in dependency["dep_kinds"])
                macros = any("proc-macro" in made["kind"] for made in package["targets"])
                if built_in and not macros and package["id"] not in seen:
                    seen.add(package["id"])
                    todo.append(package["id"])
                    found[package["name"], package["version"]] = package
    return [found[key] for key in sorted(found)]


def licence_texts(package):
    """(name, text) of each licence and notice file of the library. None when it has no licence text."""
    folder = Path(package["manifest_path"]).parent
    files = {}
    for file in folder.rglob("*"):
        inside = file.relative_to(folder)
        # Fonts have their licences in a text beside them, under the font's name.
        font = "fonts" in inside.parts[:-1] and file.suffix == ".txt"
        skipped = NOT_BUILT_IN | {ONLY_TESTS.get(package["name"])}
        if (NOTICE_FILE.search(file.name) or font) and not skipped.intersection(inside.parts[:-1]):
            files[inside.as_posix()] = file
    if package.get("license_file"):
        files[package["license_file"]] = folder / package["license_file"]
    has_licence = package.get("license_file") or any("/" not in n and LICENCE_FILE.match(n) for n in files)
    if not has_licence:
        named = re.match(r"https?://([^/]+/[^/]+/[^/#?]+)", package["repository"] or "")
        kept_in = KEPT_FROM.get(named.group(1).removesuffix(".git")) if named else None
        kept = sorted((KEPT / kept_in).iterdir()) if kept_in else []
        if not any(LICENCE_FILE.match(file.name) for file in kept):
            return []
        files.update({file.name: file for file in kept})
    texts = []
    for name, file in sorted(files.items()):
        if file.is_file() and file.suffix not in {".rs", ".py", ".sh"}:
            text = file.read_text(encoding="utf-8-sig", errors="replace").replace("\r\n", "\n").strip()
            if text:
                texts.append((name, text))
    return texts


def only_mpl(licence):
    """Whether the Mozilla Public License is one the library must be used under, not one of a choice."""
    return any("MPL" in part and " OR " not in part for part in licence.split(" AND "))


def notices(manifest=ROOT / "Cargo.toml"):
    """The whole text: a list of the libraries, then each licence text once, under the names of those it comes with.
    Stops when a library has no licence text."""
    listed = []
    # The same text comes with many libraries: (text without its line breaks) -> (text, who it comes with).
    texts = {}
    missing = []

    def add(who, text):
        texts.setdefault(" ".join(text.split()), (text, []))[1].append(who)

    for package in libraries(manifest):
        title = f"{package['name']} {package['version']}"
        licence = package["license"] or "see its text"
        found = licence_texts(package)
        if not found:
            missing.append(f"{title} ({licence})")
            continue
        entry = f"{title}\n    Licence: {licence}"
        if package["repository"]:
            entry += f"\n    From: {package['repository']}"
        if only_mpl(licence):
            entry += (
                "\n    Its source code, unchanged, is available under the Mozilla Public License at"
                f"\n    https://crates.io/api/v1/crates/{package['name']}/{package['version']}/download"
            )
        listed.append(entry)
        for name, text in found:
            add(f"{title} ({name})", text)
    if missing:
        raise SystemExit("no licence text for:\n  " + "\n  ".join(missing))
    listed.append("Code in openscrap's src/cutout, adapted from PhotoCraft\n    Licence: MIT")
    add("src/cutout, from PhotoCraft", (ROOT / "src/cutout/LICENSE-photocraft").read_text(encoding="utf-8").strip())
    for entries, found in (toolchain_notices.rust(TARGETS), toolchain_notices.mingw()):
        listed += entries
        for who, text in found:
            add(who, text)
    head = (
        "openscrap is built with the libraries listed here, which others wrote. Their licences and notices follow\n"
        "the list. openscrap's own licence is in the file LICENSE."
    )
    line = "\n\n" + "=" * 100 + "\n\n"
    sections = [f"For: {', '.join(who)}\n\n{text}" for text, who in texts.values()]
    return line.join([head + "\n\n" + "\n".join(listed), *sections]) + "\n"


def main():
    if len(sys.argv) > 2 or sys.argv[1:2] in (["-h"], ["--help"]):
        raise SystemExit(__doc__)
    out = Path(sys.argv[1]) if sys.argv[1:] else ROOT / "target/package" / NAME
    text = notices()
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8")
    print(f"{out.stat().st_size:>12,}  {out}")


if __name__ == "__main__":
    main()
