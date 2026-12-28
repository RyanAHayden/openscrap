"""T44: moves the Windows Documents folder the way OneDrive's folder backup does, and back. Runs in the Windows VM.

python prep.py where          print the Documents folder Windows tells, and the registry's value
python prep.py move DIR       make DIR the Documents folder (SHSetKnownFolderPath, the call for moving it)
python prep.py online DIR     make DIR a cloud sync folder, and every .sbm in it an online-only file (no data on disk)
python prep.py stop DIR       end the sync folder made by `online`
"""
import ctypes, os, sys, uuid, winreg
from ctypes import wintypes

DOCUMENTS = (ctypes.c_byte * 16).from_buffer_copy(uuid.UUID("FDD39AD0-238F-46AF-ADB4-6C85480369C7").bytes_le)
KEY = r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders"
shell = ctypes.windll.shell32


def check(name, result):
    print(name, hex(result & 0xFFFFFFFF))
    if result & 0x80000000:
        sys.exit(1)


def where():
    out = ctypes.c_wchar_p()
    check("SHGetKnownFolderPath", shell.SHGetKnownFolderPath(ctypes.byref(DOCUMENTS), 0, None, ctypes.byref(out)))
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, KEY) as key:
        print("Documents:", out.value, "| registry:", winreg.QueryValueEx(key, "Personal"))


class Registration(ctypes.Structure):
    _fields_ = [("size", wintypes.ULONG), ("name", wintypes.LPCWSTR), ("version", wintypes.LPCWSTR),
                ("identity", ctypes.c_void_p), ("identity_len", wintypes.DWORD),
                ("file_identity", ctypes.c_void_p), ("file_identity_len", wintypes.DWORD),
                ("provider", ctypes.c_byte * 16)]


class Policies(ctypes.Structure):
    # Hydration full (2), population always full (3: the folder listing is complete), no in-sync policy, no hard
    # links, default placeholder management.
    _fields_ = [("size", wintypes.ULONG), ("hydration", wintypes.USHORT), ("hydration_mod", wintypes.USHORT),
                ("population", wintypes.USHORT), ("population_mod", wintypes.USHORT), ("in_sync", wintypes.ULONG),
                ("hard_link", wintypes.ULONG), ("management", wintypes.ULONG)]


def online(root):
    cld = ctypes.WinDLL("cldapi.dll")
    provider = (ctypes.c_byte * 16).from_buffer_copy(uuid.uuid4().bytes_le)
    reg = Registration(0, "t44", "1", None, 0, None, 0, provider)
    reg.size = ctypes.sizeof(reg)
    pol = Policies(0, 2, 0, 3, 0, 0, 0, 0)
    pol.size = ctypes.sizeof(pol)
    check("CfRegisterSyncRoot", cld.CfRegisterSyncRoot(root, ctypes.byref(reg), ctypes.byref(pol), 0))
    for folder, _, files in os.walk(root):
        for file in files:
            if not file.endswith(".sbm"):
                continue
            path, handle = os.path.join(folder, file), wintypes.HANDLE()
            check("CfOpenFileWithOplock", cld.CfOpenFileWithOplock(path, 1 | 2, ctypes.byref(handle)))
            # 1: mark in sync, 2: dehydrate (drop the data from the disk).
            check("CfConvertToPlaceholder", cld.CfConvertToPlaceholder(handle, b"t44", 3, 1 | 2, None, None))
            cld.CfCloseHandle(handle)
            print(path, "attributes", hex(ctypes.windll.kernel32.GetFileAttributesW(path) & 0xFFFFFFFF))


if sys.argv[1] == "where":
    where()
elif sys.argv[1] == "move":
    os.makedirs(sys.argv[2], exist_ok=True)
    check("SHSetKnownFolderPath", shell.SHSetKnownFolderPath(ctypes.byref(DOCUMENTS), 0, None, sys.argv[2]))
    where()
elif sys.argv[1] == "online":
    online(sys.argv[2])
elif sys.argv[1] == "stop":
    check("CfUnregisterSyncRoot", ctypes.WinDLL("cldapi.dll").CfUnregisterSyncRoot(sys.argv[2]))
