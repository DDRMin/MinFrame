"""Check the original package, extracted development files and staged x64 DLL offline."""
import argparse
import hashlib
import subprocess
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "native/sdk-mpv-5338090df-msvc-r2"
DLL = "libmpv-2.dll"
ARCHIVE = "e1e44977b55fdeb734775b10c45c48f70c2ac49a669ff2d180763c1aa43bda36"
PINS = {
    "LICENSE.LGPL": "72b672113d642cbb8ef5dcc76938db801983c56e50b1400ab930f1a64d6dc8d9",
    DLL: "bc2bd6489ac7fdaa8dbea2313cdecee743cf2df1f05598ae678d3abcc5a649d1",
    "include/mpv/client.h": "ba4e134b75ad48ccda90c56292b04a5222b815795682bfb946300ab6edbbb12a",
    "build-details.md": "5275f8fcce5600e08a136ba494a71b6d9ca2cd03f98b00e2081283f22216755e",
}


def check(stream, expected):
    if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {stream.name}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--archive", type=Path, default=AUDIT / "libmpv.zip")
    parser.add_argument("--sdk", type=Path, default=AUDIT / "mpv")
    args = parser.parse_args()
    with args.archive.open("rb") as archive:
        check(archive, ARCHIVE)
        archive.seek(0)
        with ZipFile(archive) as package:
            for name, expected in PINS.items():
                with package.open(name) as entry, (args.sdk / name).open("rb") as local:
                    check(entry, expected)
                    check(local, expected)
                print(name, expected)
    staged = ROOT / "target/x86_64-pc-windows-msvc/release" / DLL
    with staged.open("rb") as stream:
        check(stream, PINS[DLL])
    subprocess.run(["pwsh", "-NoProfile", "-File", ROOT / "scripts/check-x64.ps1",
                    "-Path", staged, "-Dll"], check=True)


if __name__ == "__main__":
    main()
