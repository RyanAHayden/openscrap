#!/usr/bin/env python3
"""Makes the Windows download: target/package/openscrap-VERSION-windows-x64.zip.

    python3 tools/package_windows.py

It builds openscrap.exe, and puts Microsoft's DirectX Shader Compiler (dxcompiler.dll and dxil.dll) and its licences
beside it. With those two files pages are also drawn on a PC with no graphics card. They are downloaded from Microsoft's
own release, checked against the SHA-256 below, and kept in target/package/. They never go in git.

What it needs, and how to move to a newer DXC: docs/SETUP.md, "The Windows download".
"""

import hashlib
import io
import os
import subprocess
import tomllib
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target/package"
TARGET = "x86_64-pc-windows-gnu"

DXC_VERSION = "v1.10.2611"
DXC_REPO = "microsoft/DirectXShaderCompiler"
# (address, SHA-256)
DXC_ZIP = (
    f"https://github.com/{DXC_REPO}/releases/download/{DXC_VERSION}/dxc_2026_11_26.zip",
    "c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113",
)
# Not in the zip, but the licence names it.
DXC_NOTICES = (
    f"https://raw.githubusercontent.com/{DXC_REPO}/{DXC_VERSION}/ThirdPartyNotices.txt",
    "19512a5d0a015ef16d167272c164da49a604614a786206212a80ad486ed0be6d",
)
DXC_DLLS = ["dxcompiler.dll", "dxil.dll"]
DXC_LICENCES = ["LICENSE-LLVM.txt", "LICENCE-MIT.txt", "LICENSE-MS.txt"]
LICENCE_FOLDER = "licenses/DirectX Shader Compiler"

ABOUT_DXC = f"""dxcompiler.dll and dxil.dll are Microsoft's DirectX Shader Compiler, {DXC_VERSION}, unchanged.
They come from https://github.com/{DXC_REPO}/releases/tag/{DXC_VERSION}

openscrap uses them to draw pages with DirectX 12. They are not part of openscrap, and Microsoft does not endorse it.
Microsoft's terms for them are the other files in this folder. By using these two files you accept those terms.
""".replace("\n", "\r\n")


def download(source):
    """The file at this address, from target/package/ when it is there already. Stops when it is not the one we know."""
    address, expected = source
    kept = OUT / f"{DXC_VERSION}-{address.rsplit('/', 1)[1]}"
    data = kept.read_bytes() if kept.exists() else None
    if data is None or hashlib.sha256(data).hexdigest() != expected:
        with urllib.request.urlopen(address, timeout=120) as answer:
            data = answer.read()
        found = hashlib.sha256(data).hexdigest()
        if found != expected:
            raise SystemExit(f"{address} is not the file we know: SHA-256 {found}, not {expected}")
        kept.write_bytes(data)
    return data


def build():
    """Builds openscrap.exe. rustup's cargo is preferred: a distribution's own has no Windows target."""
    rustup = Path.home() / ".cargo/bin/cargo"
    cargo = os.environ.get("CARGO") or (str(rustup) if rustup.exists() else "cargo")
    command = [cargo, "build", "--release", "--locked", "--bin", "openscrap", "--target", TARGET]
    folder = ROOT / "target"
    subprocess.run([*command, "--target-dir", str(folder)], cwd=ROOT, check=True)
    return (folder / TARGET / "release/openscrap.exe").read_bytes()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    files = {}
    with zipfile.ZipFile(io.BytesIO(download(DXC_ZIP))) as dxc:
        # Microsoft's zip has backslashes in its names.
        inside = {info.filename.replace("\\", "/"): info for info in dxc.infolist()}
        for name in DXC_DLLS:
            files[name] = dxc.read(inside[f"bin/x64/{name}"])
        for name in DXC_LICENCES:
            files[f"{LICENCE_FOLDER}/{name}"] = dxc.read(inside[name])
    files[f"{LICENCE_FOLDER}/ThirdPartyNotices.txt"] = download(DXC_NOTICES)
    files[f"{LICENCE_FOLDER}/README.txt"] = ABOUT_DXC.encode()
    files["openscrap.exe"] = build()

    name = f"openscrap-{version}-windows-x64"
    package = OUT / f"{name}.zip"
    with zipfile.ZipFile(package, "w", zipfile.ZIP_DEFLATED) as out:
        for path in sorted(files):
            out.writestr(f"{name}/{path}", files[path])
            print(f"{len(files[path]):>12,}  {path}")
    print(f"{package.stat().st_size:>12,}  {package.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
