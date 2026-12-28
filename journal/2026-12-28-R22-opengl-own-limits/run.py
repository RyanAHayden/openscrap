"""R22: python3 run.py EXE NAME [KEY=VALUE ...]

Starts `EXE --editor` in a private headless sway, waits, takes NAME.png and writes what the app
printed to NAME.txt, both beside this file.
"""
import glob, os, subprocess, sys, tempfile, time

here = os.path.dirname(os.path.abspath(__file__))
exe, name, extra = sys.argv[1], sys.argv[2], sys.argv[3:]
with tempfile.TemporaryDirectory(prefix="r22") as rt:
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, XDG_CONFIG_HOME=rt + "/c", XDG_DATA_HOME=rt + "/d")
    for k in ("WAYLAND_DISPLAY", "DISPLAY", "SWAYSOCK", "WGPU_BACKEND"):
        env.pop(k, None)
    conf = rt + "/sway.conf"
    with open(conf, "w") as f:
        f.write("output HEADLESS-1 resolution 1280x800\ndefault_border none\n")
    headless = dict(env, WLR_BACKENDS="headless", WLR_LIBINPUT_NO_DEVICES="1")
    sway = subprocess.Popen(["sway", "-c", conf], env=headless, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    app = None
    try:
        for _ in range(100):
            socks = [s for s in glob.glob(rt + "/wayland-*") if not s.endswith(".lock")]
            if socks:
                break
            time.sleep(0.1)
        else:
            sys.exit("no sway socket")
        env["WAYLAND_DISPLAY"] = os.path.basename(socks[0])
        env.update(kv.split("=", 1) for kv in extra if "=" in kv)
        files = [a for a in extra if "=" not in a]
        with open(f"{here}/{name}.txt", "w") as out:
            app = subprocess.Popen([exe, "--editor", *files], env=env, stdout=out, stderr=subprocess.STDOUT)
            time.sleep(float(os.environ.get("R22_WAIT", "8")))
            print("exit:", "still running" if app.poll() is None else app.poll())
            subprocess.run(["grim", f"{here}/{name}.png"], env=env, check=True, timeout=20)
    finally:
        for p in (app, sway):
            if p and p.poll() is None:
                p.terminate()
                p.wait(timeout=10)
