"""F95a: clicks through the installer and the uninstaller in the VM's console session, with a picture of each page."""
import ctypes, os, subprocess, time, winreg
from PIL import ImageGrab
u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\f95a\\"
APP = os.path.expandvars(r"%LOCALAPPDATA%\Programs\openscrap")
log = open(B + "log.txt", "w")
def shot(n):
    ImageGrab.grab().save(B + n + ".png")
def key(*ks):
    for k in ks: u.keybd_event(k, 0, 0, 0)
    for k in reversed(ks): u.keybd_event(k, 0, 2, 0)
def front(title, secs=60):
    end = time.time() + secs
    while time.time() < end:
        h = u.FindWindowW("#32770", title) or u.FindWindowW("#32770", title + " ")
        if h:
            time.sleep(1.5); key(0x12); u.SetForegroundWindow(h); time.sleep(1); return h
        time.sleep(.5)
    print("no window", title, file=log)
ALT, A, F, N, U, R, SPACE, ENTER, ESC = 0x12, 0x41, 0x46, 0x4E, 0x55, 0x52, 0x20, 0x0D, 0x1B
def alt(k): key(ALT, k)
for name in ["setup"]:
    p = subprocess.Popen([B + name + ".exe"])
    front("openscrap Setup"); shot(name + "-1")
    if name == "setup":
        alt(A)
    time.sleep(25); front("openscrap Setup"); shot(name + "-2")
    print(name, sorted(os.listdir(APP)) if os.path.isdir(APP) else None, file=log, flush=True)
    if name == "nodxc-setup":
        alt(N); time.sleep(2); front("openscrap Setup", 5)
        alt(R); time.sleep(1); shot(name + "-3")   # untick Run
    else:
        alt(N); time.sleep(2); shot(name + "-3")
    alt(F); time.sleep(12); shot(name + "-4")
    print(name, "exit", p.poll(), file=log, flush=True)
# openscrap is open now, from the last page's tick
print(subprocess.run(["tasklist", "/fi", "imagename eq openscrap.exe"], capture_output=True, text=True).stdout, file=log, flush=True)
subprocess.Popen([APP + r"\uninstall.exe"])
front("openscrap Uninstall"); shot("un-1")
alt(U); time.sleep(4); shot("un-2")
subprocess.run(["taskkill", "/f", "/im", "openscrap.exe"]); time.sleep(2)
key(ALT, R); time.sleep(6); shot("un-3")
front("openscrap Uninstall", 5); alt(F); time.sleep(2)
print("left", os.path.isdir(APP) and os.listdir(APP), file=log)
log.close()
open(B + "done.txt", "w").close()
