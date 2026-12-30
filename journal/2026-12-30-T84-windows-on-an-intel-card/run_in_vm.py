"""T84: runs T73's window_windows.py in the Windows VM's own session, and lists the graphics files in use.

window_windows.py only works in the session a person sees, so a scheduled task starts it. While it runs, this
looks at the graphics driver files that openscrap has loaded: Intel's own, and Windows' software renderer.
Both can be loaded at once, so the list alone does not prove which one draws.

    python run_in_vm.py SCRAPBOOK SECONDS [NAME=VALUE...]
"""
import os
import subprocess
import sys
import time

B = "C:\\t73\\"
DRIVERS = ("igd12", "igc64", "igvk64", "igxelp", "igd10", "d3d10warp", "d3d12core", "d3d12.dll", "vulkan-1", "dxcompiler",
           "opengl32")


def quiet(*command):
    return subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace").stdout


def loaded():
    said = quiet("tasklist", "/m", "/fi", "imagename eq openscrap.exe", "/fo", "csv").lower()
    names = {name.strip(' "\r\n') for name in said.replace('"', ",").split(",")}
    return {name for name in names if name.startswith(DRIVERS)}


book, seconds, *settings = sys.argv[1:]
for name in ("done.txt", "log.txt", "first-app.txt", "second-app.txt", "first.png", "second.png"):
    if os.path.exists(B + name):
        os.remove(B + name)
with open(B + "job.cmd", "w") as job:
    job.writelines(f"set {setting}\n" for setting in settings)
    job.write(f'"{sys.executable.replace("python.exe", "pythonw.exe")}" {B}window_windows.py {book} {seconds}\n')
quiet("schtasks", "/create", "/f", "/tn", "t84", "/sc", "once", "/st", "00:00", "/it", "/rl", "highest", "/tr", B + "job.cmd")
quiet("schtasks", "/run", "/tn", "t84")

files, end = set(), time.time() + 2 * float(seconds) + 90
while not os.path.exists(B + "done.txt") and time.time() < end:
    time.sleep(5)
    files |= loaded()
print("ended" if os.path.exists(B + "done.txt") else "NOT ENDED", book, seconds, *settings)
print("graphics files in openscrap:", *sorted(files))
for name in ("log.txt", "first-app.txt", "second-app.txt"):
    if os.path.exists(B + name):
        print("--", name)
        with open(B + name, encoding="utf-8", errors="replace") as said:
            print("".join(said.readlines()[:30]))
