"""T81: a stand-in for the running OneDrive program. Runs in the Windows VM and stays up.

python provider.py ROOT CLOUD DELAY [fail]

Reads every file under ROOT into memory (the "server"; CLOUD gets a copy, to put ROOT back from between rounds), makes
ROOT a cloud sync folder (Windows Cloud Files API) and every file in it online-only. Then it answers Windows' requests
for a file's data, each after DELAY seconds, as a download would. With "fail" it answers that the download failed.
Log: C:\\t81\\provider.txt. Ends, and unregisters ROOT, when C:\\t81\\stop.txt appears.
"""
import ctypes, os, shutil, sys, threading, time, uuid
from ctypes import wintypes

ROOT, CLOUD, DELAY = sys.argv[1], sys.argv[2], float(sys.argv[3])
FAIL = "fail" in sys.argv[4:]
cld = ctypes.WinDLL("cldapi.dll")
LL, P, D = ctypes.c_longlong, ctypes.c_void_p, wintypes.DWORD


def struct(name, *fields):
    return type(name, (ctypes.Structure,), {"_fields_": list(fields)})


Registration = struct("Registration", ("size", D), ("name", wintypes.LPCWSTR), ("version", wintypes.LPCWSTR),
                      ("identity", P), ("identity_len", D), ("file_identity", P), ("file_identity_len", D),
                      ("provider", ctypes.c_byte * 16))
Policies = struct("Policies", ("size", D), ("hydration", wintypes.USHORT), ("hydration_mod", wintypes.USHORT),
                  ("population", wintypes.USHORT), ("population_mod", wintypes.USHORT), ("in_sync", D),
                  ("hard_link", D), ("management", D))
Info = struct("Info", ("size", D), ("connection", LL), ("context", P), ("guid", wintypes.LPCWSTR),
              ("dos", wintypes.LPCWSTR), ("serial", D), ("root_id", LL), ("root_identity", P),
              ("root_identity_len", D), ("file_id", LL), ("file_size", LL), ("identity", P), ("identity_len", D),
              ("path", wintypes.LPCWSTR), ("transfer", LL), ("priority", ctypes.c_ubyte), ("vector", P),
              ("process", P), ("request", LL))
Fetch = struct("Fetch", ("size", D), ("pad", D), ("flags", D), ("offset", LL), ("length", LL), ("opt_offset", LL),
               ("opt_length", LL))
OpInfo = struct("OpInfo", ("size", D), ("type", D), ("connection", LL), ("transfer", LL), ("vector", P),
                ("status", P), ("request", LL))
Transfer = struct("Transfer", ("size", D), ("pad", D), ("flags", D), ("status", ctypes.c_long), ("buffer", P),
                  ("offset", LL), ("length", LL))
CALLBACK = ctypes.WINFUNCTYPE(None, ctypes.POINTER(Info), ctypes.POINTER(Fetch))
Entry = struct("Entry", ("type", D), ("callback", CALLBACK))
start, lock = time.monotonic(), threading.Lock()
# While two files are waited for, opening any file here could stall for 60 s, without openscrap too. So the log stays
# open, and the "server's" files are read into memory at the start.
LOG = open("C:\\t81\\provider.txt", "a", encoding="utf-8", buffering=1)
DATA = {}


def log(*a):
    with lock:
        LOG.write(f"{time.monotonic() - start:7.2f} " + " ".join(map(str, a)) + "\n")


def check(name, result):
    if result & 0x80000000:
        log("FAILED", name, hex(result & 0xFFFFFFFF))
        sys.exit(1)


def fetch(info, params):
    try:
        i, f = info.contents, params.contents
        name = ctypes.string_at(i.identity, i.identity_len).decode("utf-16-le")
        offset, length, connection, transfer, request = f.offset, f.length, i.connection, i.transfer, i.request
        log("asked for", name, "offset", offset, "length", length)
        threading.Thread(target=answer, args=(name, offset, length, connection, transfer, request)).start()
    except Exception as e:
        log("ERR", repr(e))


def answer(name, offset, length, connection, transfer, request):
    try:
        time.sleep(DELAY)
        data = DATA[name][offset:offset + length]
        buffer = ctypes.create_string_buffer(data, len(data))
        op = OpInfo(ctypes.sizeof(OpInfo), 0, connection, transfer, None, None, request)
        # Meant as "no network", but Windows gave the app error 375 (property store version) for it: any failure does.
        status = ctypes.c_long(0xC000CF06).value if FAIL else 0
        t = Transfer(ctypes.sizeof(Transfer), 0, 0, status, None if FAIL else ctypes.addressof(buffer), offset, length)
        log("sending", name)
        result = cld.CfExecute(ctypes.byref(op), ctypes.byref(t))
        log("refused" if FAIL else "sent", name, len(data), "bytes, result", hex(result & 0xFFFFFFFF))
    except Exception as e:
        log("ERR", repr(e))


def attributes(path):
    return hex(ctypes.windll.kernel32.GetFileAttributesW(path) & 0xFFFFFFFF)


shutil.copytree(ROOT, CLOUD, dirs_exist_ok=True)
reg = Registration(ctypes.sizeof(Registration), "t81", "1", None, 0, None, 0,
                   (ctypes.c_byte * 16).from_buffer_copy(uuid.uuid4().bytes_le))
# Hydration full (2), population always full (3): the folder listing is complete.
pol = Policies(ctypes.sizeof(Policies), 2, 0, 3, 0, 0, 0, 0)
check("CfRegisterSyncRoot", cld.CfRegisterSyncRoot(ROOT, ctypes.byref(reg), ctypes.byref(pol), 0))
files = []
for folder, _, names in os.walk(ROOT):
    for name in names:
        path, handle = os.path.join(folder, name), wintypes.HANDLE()
        with open(path, "rb") as file:
            DATA[os.path.relpath(path, ROOT)] = file.read()
        identity = os.path.relpath(path, ROOT).encode("utf-16-le")
        check("CfOpenFileWithOplock", cld.CfOpenFileWithOplock(path, 1 | 2, ctypes.byref(handle)))
        # 1: mark in sync, 2: dehydrate (drop the data from the disk).
        check("CfConvertToPlaceholder", cld.CfConvertToPlaceholder(handle, identity, len(identity), 1 | 2, None, None))
        cld.CfCloseHandle(handle)
        files.append(path)
        log("online-only", path, "attributes", attributes(path))
callback = CALLBACK(fetch)
table = (Entry * 2)(Entry(0, callback), Entry(0xFFFFFFFF, CALLBACK()))
key = LL()
check("CfConnectSyncRoot", cld.CfConnectSyncRoot(ROOT, table, None, 0, ctypes.byref(key)))
log("connected, delay", DELAY, "fail" if FAIL else "")
while not os.path.exists("C:\\t81\\stop.txt"):
    time.sleep(0.3)
for path in files:
    log("at the end", path, "attributes", attributes(path) if os.path.exists(path) else "gone")
check("CfDisconnectSyncRoot", cld.CfDisconnectSyncRoot(key))
check("CfUnregisterSyncRoot", cld.CfUnregisterSyncRoot(ROOT))
log("ended")
os.remove("C:\\t81\\stop.txt")
