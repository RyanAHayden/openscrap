"""F85: python3 run.py EXE OUTDIR NAME [KEY=VALUE ...] [FILE.sbm]

Starts `EXE --editor` in a private headless sway and takes a screenshot about every half second for
F85_WAIT seconds (default 20). Prints when the screen's look changes, with the share of black
pixels. Writes the last picture to OUTDIR/NAME.png and what the app printed to OUTDIR/NAME.txt.
"""
import glob, os, subprocess, sys, tempfile, time

exe, outdir, name, extra = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]


def shot(env):
    ppm = subprocess.run(["grim", "-t", "ppm", "-"], env=env, check=True, timeout=30, capture_output=True).stdout
    pixels = ppm.split(b"\n", 3)[3]
    # Every 97th pixel is enough to tell a black window from a drawn one.
    some = [pixels[i : i + 3] for i in range(0, len(pixels), 3 * 97)]
    return hash(pixels), sum(p == b"\0\0\0" for p in some) / len(some)


with tempfile.TemporaryDirectory(prefix="f85") as rt:
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, XDG_CONFIG_HOME=rt + "/c", XDG_DATA_HOME=rt + "/d")
    for k in ("WAYLAND_DISPLAY", "DISPLAY", "SWAYSOCK", "WGPU_BACKEND"):
        env.pop(k, None)
    conf = rt + "/sway.conf"
    with open(conf, "w") as f:
        f.write("output HEADLESS-1 resolution 1280x800\noutput * bg #ff00ff solid_color\ndefault_border none\n")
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
        time.sleep(1)
        env.update(kv.split("=", 1) for kv in extra if "=" in kv)
        files = [a for a in extra if "=" not in a]
        with open(f"{outdir}/{name}.txt", "w") as out:
            app = subprocess.Popen([exe, "--editor", *files], env=env, stdout=out, stderr=subprocess.STDOUT)
            start, last = time.monotonic(), None
            while time.monotonic() - start < float(os.environ.get("F85_WAIT", "20")):
                at = time.monotonic() - start
                look, black = shot(env)
                if look != last:
                    print(f"{at:5.1f} s: changed, {black:.0%} black")
                    last = look
                time.sleep(0.5)
            print("exit:", "still running" if app.poll() is None else app.poll())
            subprocess.run(["grim", f"{outdir}/{name}.png"], env=env, check=True, timeout=30)
    finally:
        for p in (app, sway):
            if p and p.poll() is None:
                p.terminate()
                p.wait(timeout=10)
