"""Starts the kept b67 task (the console session) and waits for window_windows.py to end.
    python go.py EXE BOOK SECONDS [NAME=VALUE...]"""
import os, shutil, subprocess, sys, time
B = "C:\\t73\\"
t = time.time()
exe, book, secs = sys.argv[1:4]
for f in ("done.txt", "log.txt", "warm", "lat2", "dontwait", "both", "first-app.txt", "second-app.txt"):
    if os.path.exists(B + f): os.remove(B + f)
shutil.copyfile(B + exe, B + "openscrap.exe")
sets = "".join(f"set {pair}\n" for pair in sys.argv[4:])
with open(B + "job.cmd", "w") as f:
    f.write(sets + f"pythonw {B}window_windows.py {B}books\\{book} {secs}\n")
subprocess.run(["schtasks", "/run", "/tn", "b67"], stdin=subprocess.DEVNULL, check=True, stdout=subprocess.DEVNULL)
end = time.time() + 2 * float(secs) + 60
while not os.path.exists(B + "done.txt") and time.time() < end: time.sleep(.2)
print("done" if os.path.exists(B + "done.txt") else "NOT DONE", exe, sys.argv[2:], round(time.time() - t), "s")
for f in ("log.txt", "first-app.txt", "second-app.txt"):
    if os.path.exists(B + f): print("--", f); print("".join(open(B + f).readlines()[:26]))
