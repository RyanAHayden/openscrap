"""B49: what ui.py leaves out: PowerShell, Ctrl+C in the terminal openscrap was started from, and the installer's last page.

Runs as ui.py does, under pythonw. more.py FOLDER: FOLDER has setup.exe, and gets log.txt and pictures."""
import ctypes, os, subprocess, sys, time, traceback
from ctypes import wintypes
from PIL import ImageGrab
u = ctypes.windll.user32
u.SetProcessDPIAware()
D = "C:\\b49\\" + sys.argv[1] + "\\"
APP = os.path.expandvars(r"%LOCALAPPDATA%\Programs\openscrap")
QUIET, NEW_CONSOLE = 0x08000000, 0x10
SHIFT, CTRL, ALT, ENTER = 0x10, 0x11, 0x12, 0x0D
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
def new(before): return {h: w for h, w in windows().items() if h not in before}
def key(*ks):
    for k in ks: u.keybd_event(k, 0, 0, 0)
    for k in reversed(ks): u.keybd_event(k, 0, 2, 0)
    time.sleep(.03)
def line(text):
    for c in text:
        v = u.VkKeyScanW(ord(c)); key(*([SHIFT] if v >> 8 & 1 else []), v & 0xFF)
    key(ENTER)
def front(h): key(ALT); u.SetForegroundWindow(h); time.sleep(1)
def close(before):
    for h in new(before): u.PostMessageW(h, 0x10, 0, 0)
    time.sleep(2)
def kill(): subprocess.run(["taskkill", "/f", "/im", "openscrap.exe"], capture_output=True, creationflags=QUIET); time.sleep(2)
def capture(name, command):
    r = subprocess.run(["powershell", "-NoProfile", "-Command", command], capture_output=True, text=True, creationflags=QUIET, cwd=APP)
    say(f"== {name}: {r.stdout.strip()!r} {r.stderr.strip()[:200]!r}")
def setup_window():
    end = time.time() + 60
    while time.time() < end:
        h = u.FindWindowW("#32770", "openscrap Setup ") or u.FindWindowW("#32770", "openscrap Setup")
        if h: time.sleep(2); return h
        time.sleep(.5)
try:
    # The installer's last page, with its tick to run openscrap.
    subprocess.Popen([D + "setup.exe"]); time.sleep(6)
    front(setup_window()); key(ALT, 0x41); time.sleep(30)          # I Agree
    front(setup_window()); key(ALT, 0x4E); time.sleep(3)           # Next
    shot("last-page")
    before = set(windows())
    key(ALT, 0x46); time.sleep(15)                                 # Finish
    say("== from the installer's last page:", list(new(before).values())); shot("from-last-page"); kill()

    before = set(windows())
    subprocess.Popen("powershell -NoProfile -NoExit", creationflags=NEW_CONSOLE, cwd=APP); time.sleep(12)
    for command in [r".\openscrap.exe --version", r".\openscrap.exe --wrong"]: line(command); time.sleep(4)
    shot("powershell"); close(before)
    capture("captured by PowerShell", '$v = & .\\openscrap.exe --version; "[$v] exit $LASTEXITCODE"')
    capture("captured through Out-String", '$v = & .\\openscrap.exe --version | Out-String; "[$($v.Trim())] exit $LASTEXITCODE"')

    before = set(windows())
    subprocess.Popen("cmd.exe /k", creationflags=NEW_CONSOLE, cwd=APP); time.sleep(8)
    line("openscrap.exe"); time.sleep(15); shot("ctrl-c-before")
    console = [h for h, (c, _) in new(before).items() if c in ("CASCADIA_HOSTING_WINDOW_CLASS", "ConsoleWindowClass")]
    front(console[0]); key(CTRL, 0x43); time.sleep(4); shot("ctrl-c-after")
    say("== after Ctrl+C in its terminal:", list(new(before).values()))
    kill(); close(before)

    say("uninstall exit", subprocess.run([APP + r"\uninstall.exe", "/S"]).returncode); time.sleep(5)
    say("program folder left:", os.path.exists(APP))
except Exception: say(traceback.format_exc())
log.close()
open(r"C:\b49\done.txt", "w").close()
