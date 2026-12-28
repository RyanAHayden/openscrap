"""B49: installs openscrap, starts it as a person does, and lists the windows that come; then uses it from a terminal.

Runs under pythonw, so it has no console of its own. ui.py FOLDER: FOLDER has setup.exe, and gets log.txt and pictures.
With crash.exe there too, it is also started from Explorer: a build with a made-up crash (F91)."""
import ctypes, os, subprocess, sys, time, traceback
from ctypes import wintypes
from PIL import ImageGrab
u = ctypes.windll.user32
u.SetProcessDPIAware()
D = "C:\\b49\\" + sys.argv[1] + "\\"
APP = os.path.expandvars(r"%LOCALAPPDATA%\Programs\openscrap")
EXE = APP + r"\openscrap.exe"
LINK = os.path.expandvars(r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\openscrap.lnk")
QUIET = 0x08000000  # CREATE_NO_WINDOW
log = open(D + "log.txt", "w", encoding="utf-8")
def say(*what): print(*what, file=log, flush=True)
def shot(n): ImageGrab.grab().save(D + n + ".png")
def windows():
    found = {}
    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def one(h, _):
        if u.IsWindowVisible(h):
            t, c = ctypes.create_unicode_buffer(200), ctypes.create_unicode_buffer(200)
            u.GetWindowTextW(h, t, 200); u.GetClassNameW(h, c, 200)
            found[h] = (c.value, t.value)
        return True
    u.EnumWindows(one, 0)
    return found
def key(*ks):
    for k in ks: u.keybd_event(k, 0, 0, 0)
    for k in reversed(ks): u.keybd_event(k, 0, 2, 0)
    time.sleep(.03)
def type_text(text):
    for c in text:
        v = u.VkKeyScanW(ord(c)); key(*([0x10] if v >> 8 & 1 else []), v & 0xFF)
def kill(): subprocess.run(["taskkill", "/f", "/im", "openscrap.exe"], capture_output=True, creationflags=QUIET); time.sleep(2)
def started(name, how, wait=15):
    before = set(windows())
    how(); time.sleep(wait)
    say(f"== {name}: the windows that came:")
    for h, (c, t) in windows().items():
        if h not in before: say(f"   {c!r} {t!r}")
    shot(name)
def terminal(name, *commands, secs=4):
    before = set(windows())
    subprocess.Popen("cmd.exe /k cd /d " + APP, creationflags=0x10); time.sleep(3)  # CREATE_NEW_CONSOLE
    for c in commands: type_text(c); key(0x0D); time.sleep(secs)
    shot(name)
    for h in set(windows()) - before: u.PostMessageW(h, 0x10, 0, 0)
    time.sleep(2)
def piped(name, line):
    r = subprocess.run(line, capture_output=True, text=True, creationflags=QUIET, cwd=APP)
    say(f"== {name}: exit {r.returncode}\n   out {r.stdout.strip()!r}\n   err {r.stderr.strip()[:90]!r}")
def file(name): return open(D + name).read().strip()[:60] if os.path.exists(D + name) else None
try:
    code = subprocess.run([D + "setup.exe", "/S"]).returncode
    say("install exit", code)
    if code: raise SystemExit
    started("start-menu-entry", lambda: subprocess.Popen(["explorer.exe", LINK])); kill()
    started("explorer", lambda: subprocess.Popen(["explorer.exe", EXE])); kill()
    def by_keys(): key(0x5B); time.sleep(3); type_text("openscrap"); time.sleep(4); key(0x0D)
    started("start-menu-typed", by_keys); kill()
    terminal("terminal", "openscrap.exe --version", "openscrap.exe --wrong", "openscrap.exe --editor nosuch.sbm")
    terminal("terminal-ps", "powershell -NoProfile", ".\\openscrap.exe --version", ".\\openscrap.exe --wrong")
    piped("version, piped", [EXE, "--version"])
    piped("bad argument, piped", [EXE, "--wrong"])
    piped("PowerShell capture", ["powershell", "-NoProfile", "-Command", "$v = & .\\openscrap.exe --version; \"got [$v] exit $LASTEXITCODE\""])
    # In a real console, one of the two sent to a file: the other still goes to the console.
    terminal("terminal-files", f"openscrap.exe --version > {D}out.txt", f"openscrap.exe --wrong 2> {D}err.txt",
             f"openscrap.exe --wrong > {D}only-out.txt")
    say("== to files: out", repr(file("out.txt")), "err", repr(file("err.txt")), "only out", repr(file("only-out.txt")))
    if os.path.exists(D + "crash.exe"):
        started("crash", lambda: subprocess.Popen(["explorer.exe", D + "crash.exe"]), 25)
        say("crash.txt:", open(os.path.expandvars(r"%APPDATA%\openscrap\crash.txt")).read()[:300])
        key(0x0D); time.sleep(2)
        say("left after OK:", [w for w in windows().values() if "openscrap" in w[1]])
        subprocess.run(["taskkill", "/f", "/im", "crash.exe"], capture_output=True, creationflags=QUIET)
    kill()
    say("uninstall exit", subprocess.run([APP + r"\uninstall.exe", "/S"]).returncode); time.sleep(5)
    say("program folder left:", os.path.exists(APP))
except (Exception, SystemExit): say(traceback.format_exc())
log.close()
open(r"C:\b49\done.txt", "w").close()
