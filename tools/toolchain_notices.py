"""The notices of what the compiler builds into the program, which Cargo.lock does not name: the Rust standard library
with the crates inside it, and for Windows the MinGW-w64 runtime. Used by library_notices.py.

The Rust texts are read from the compiler that builds, so they are those of its version; those its notice page leaves
out are kept in tools/library_licences/rust-std/. MinGW-w64's are kept in
tools/library_licences/mingw-w64/, as the computer that makes a package need not have it installed.
"""

import html
import os
import re
import subprocess
from pathlib import Path

MINGW = Path(__file__).resolve().parent / "library_licences/mingw-w64"
KEPT = MINGW.parent / "rust-std"
# Libraries that come with the compiler but are only in test programs.
ONLY_TESTS = {"getopts", "test"}
# The parts of the standard library written in its own repository: its licence covers them.
IN_TREE = set(
    "alloc core panic_abort panic_unwind proc_macro profiler_builtins std std_detect sysroot unwind "
    "rustc_std_workspace_alloc rustc_std_workspace_core rustc_std_workspace_std".split()
)


def sysroot():
    rustup = Path.home() / ".cargo/bin/rustc"
    rustc = os.environ.get("RUSTC") or (str(rustup) if rustup.exists() else "rustc")
    answer = subprocess.run([rustc, "--print", "sysroot"], check=True, stdout=subprocess.PIPE, text=True)
    return Path(answer.stdout.strip())


def built_libraries(root, targets):
    """The names of the standard library's parts, for those of the targets that are installed. A computer need not
    have both: the one that makes the Windows package has Windows', so that package misses none."""
    files = [file for target in targets for file in (root / "lib/rustlib" / target / "lib").glob("lib*.rlib")]
    return {file.stem.removeprefix("lib").rsplit("-", 1)[0] for file in files} - ONLY_TESTS


def plain(markup):
    lines = (line.strip() for line in html.unescape(re.sub(r"<[^>]*>", "", markup)).splitlines())
    return "\n".join(line for line in lines if line)


def rust(targets):
    """The list entries and the (who, text) pairs of the Rust standard library. Stops when a text is missing."""
    root = sysroot()
    docs = root / "share/doc/rust"
    page = docs / "COPYRIGHT-library.html"
    if not page.is_file():
        raise SystemExit(f"no notices of the Rust standard library: {page} is not there")
    page = page.read_text(encoding="utf-8").replace("\r\n", "\n")
    own, others = page.split('id="in-tree-files"', 1)[1].split('id="out-of-tree-dependencies"', 1)
    own = plain(own.split(">", 1)[1].rsplit("<h2", 1)[0])
    listed = ["The Rust standard library\n    Licence: MIT OR Apache-2.0\n    From: https://github.com/rust-lang/rust"]
    texts = [("the Rust standard library", own)]
    ids = set()
    for licence in re.findall(r"^License: (.*)$", own, re.M):
        ids.update(word for word in re.split(r"\s+(?:AND|OR|WITH)\s+|[()]", licence) if word.strip())
    for name in sorted(ids):
        text = (docs / "licenses" / f"{name}.txt").read_text(encoding="utf-8").strip()
        texts.append((f"the Rust standard library ({name})", text))

    built = built_libraries(root, targets)
    found = set()
    for section in others.split("<h3>📦 ")[1:]:
        name, version = re.match(r"(.+?)-(\d+\.\d+\.\d+[^<]*)</h3>", section).groups()
        if name.replace("-", "_") not in built:
            continue
        title = f"{name} {version}"
        notices = re.findall(r"<summary><code>(.*?)</code></summary>\s*<pre>(.*?)</pre>", section, re.S)
        if not notices:
            raise SystemExit(f"no licence text for {title}, in the Rust standard library")
        licence = plain(re.search(r"<b>License:</b>(.*?)</p>", section, re.S).group(1))
        listed.append(f"{title}, in the Rust standard library\n    Licence: {licence}")
        texts += [(f"{title} ({file})", html.unescape(text).strip()) for file, text in notices]
        found.add(name.replace("-", "_"))
    # Rust's page leaves some out, different ones from version to version: their texts are kept here.
    for name in sorted(built - found - IN_TREE):
        kept = sorted((KEPT / name).iterdir()) if (KEPT / name).is_dir() else []
        if not kept:
            raise SystemExit(f"no licence text for {name}, in the Rust standard library")
        listed.append(f"{name}, in the Rust standard library")
        texts += [(f"{name} ({file.name})", read(file)) for file in kept]
    return listed, texts


def read(file):
    return file.read_text(encoding="utf-8-sig").replace("\r\n", "\n").strip()


def mingw():
    """The same, for the MinGW-w64 runtime."""
    listed = ["The MinGW-w64 runtime, in the Windows program\n    From: https://www.mingw-w64.org"]
    texts = [(f"the MinGW-w64 runtime ({file.name})", read(file)) for file in sorted(MINGW.iterdir())]
    return listed, texts
