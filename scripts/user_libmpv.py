"""Approve one personally reviewed AMD64 library for this user, or revoke its digest."""
import argparse
from pathlib import Path
import re
import winreg
from package_windows import audit, checked, dumpbin

KEY = r"Software\DDRMin\MinFrame\UserLibraries"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--approve", type=Path, metavar="DLL")
    action.add_argument("--revoke", action="store_true")
    parser.add_argument("--sha256", required=True, help="Digest from your trusted build")
    args = parser.parse_args()
    pin = args.sha256.lower()
    if not re.fullmatch("[0-9a-f]{64}", pin):
        parser.error("Expected a 64-digit SHA-256")
    if args.revoke:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, KEY, 0, winreg.KEY_SET_VALUE) as key:
            winreg.DeleteValue(key, pin)
        return
    dll = args.approve
    if dll.name != "libmpv-2.dll" or dll.is_symlink() or not (dll.parent / "minframe.exe").is_file():
        parser.error("Choose the real libmpv-2.dll beside minframe.exe")
    path = dll.resolve(strict=True)
    if not re.fullmatch(r"[A-Za-z]:\\.+", str(path)):
        parser.error("Use a local drive")
    info = audit(checked(path, pin), dumpbin())
    if info["sha256"] != pin:
        raise ValueError("Library changed during review")
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, KEY) as key:
        winreg.SetValueEx(key, pin, 0, winreg.REG_SZ, "\\\\?\\" + str(path))
    print("Approved", path, pin)


if __name__ == "__main__":
    main()
