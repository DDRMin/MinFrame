"""Windows x64 offline packaging. Nothing here publishes or installs software."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tempfile
import tomllib
import urllib.request
from urllib.parse import urlsplit
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
TRIPLE = "x86_64-pc-windows-msvc"
BIN = TARGET / TRIPLE / "release"
ASSETS = ROOT / "packaging/windows"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
NAME = f"MinFrame-{VERSION}-windows-x64"
VERIFY = runpy.run_path(str(ROOT / "scripts/verify-engine.py"))
NSIS = "3.13.7507.353"
NSIS_HASH = "22da08f172a757c7e3bce05273250d535876487da2d96c4bb0767672a003fd75"
NSIS_FILES = {
    "Bin/makensis.exe": "3c73284dd7464526347ec2179a50b396815ccaa8b379039bb4cf5198db6520ce",
    "Bin/zlib1.dll": "4f8037c1fcfee9a757cc808c4855128fb68810cf4df60eee1667d5bbfd219ea8",
    "Stubs/zlib-amd64-unicode": "bb045c8a0895952060d6f6ddc1e71ed1f67553816e854bd27e156fee651cc770",
    "Stubs/uninst": "ba82bb5d90262417a18cec6631bbd8b880020eb159b45f264a9145196dfb8f3a",
    "COPYING": "53582b3def0f21a168cc872450db1652e5afbb4b692700aabb4fe20e1459134c",
}
SYSTEM = set("""advapi32 avicap32 avrt bcrypt bcryptprimitives cfgmgr32 comctl32 combase
api-ms-win-shcore-scaling-l1-1-1
comdlg32 crypt32 d2d1 d3d11 dcomp dwmapi dwrite dxgi gdi32 imm32 iphlpapi kernel32
ncrypt normaliz ntdll ole32 oleaut32 opengl32 rpcrt4 secur32 setupapi shcore shell32
shlwapi uiautomationcore user32 userenv usp10 uxtheme version windowscodecs winmm
ws2_32 wsock32""".split())


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def checked(path, expected):
    if digest(path) != expected:
        raise ValueError(f"Unreviewed input {path}")
    return path


def obtain(path, url, expected, fetch):
    if not path.exists() and fetch:
        if urlsplit(url).scheme != "https" or urlsplit(url).username:
            raise ValueError("Expected HTTPS archive URL without credentials")
        path.parent.mkdir(exist_ok=True, parents=True)
        with urllib.request.urlopen(url, timeout=120) as response, path.open("xb") as f:
            shutil.copyfileobj(response, f)
    if not path.is_file():
        raise FileNotFoundError(f"Supply {path.name} or use -Fetch. Never substitute another revision.")
    return checked(path, expected)


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def output(*args):
    return subprocess.check_output(args, text=True, encoding="utf8", errors="replace")


def pe(path):
    checks = []
    if path.suffix.lower() == ".dll":
        checks.append("-Dll")
    elif path.name in ("minframe.exe", "Uninstall.exe", NAME + "-setup.exe"):
        checks.append("-Gui")
    run("pwsh", "-NoProfile", "-File", ROOT / "scripts/check-x64.ps1", "-Path", path, *checks)


def dumpbin():
    locator = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    vs = output(locator, "-latest", "-products", "*", "-requires",
                "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath").strip()
    return max((Path(vs) / "VC/Tools/MSVC").glob("*/bin/Hostx64/x64/dumpbin.exe"))


def audit(path, dump):
    pe(path)
    if path.suffix == ".exe":
        info = subprocess.check_output(["pwsh", "-NoProfile", "-Command",
            "(Get-Item -LiteralPath $env:MF_VERSION_FILE).VersionInfo.ProductVersion"],
            env=dict(os.environ, MF_VERSION_FILE=str(path)), text=True)
        if info.strip() != VERSION:
            raise ValueError(f"Version mismatch for {path.name}")
    data = output(dump, "/nologo", "/dependents", path)
    imports = sorted(set(re.findall(r"^\s+([\w.-]+\.dll)\s*$", data.lower(), re.M)))
    if not imports:
        raise ValueError(f"Cannot inspect {path}")
    for name in imports:
        if name[:-4] not in SYSTEM and not re.fullmatch(r"api-ms-win-(core|crt)-[\w-]+\.dll", name):
            raise ValueError(f"Unreviewed dependency {name} of {path.name}")
    if path.name == "libmpv-2.dll":
        exports = output(dump, "/exports", path)
        ffi = (ROOT / "crates/mpv-backend/src/ffi.rs").read_text()
        required = re.findall(r"^\s+(\w+):\s*fn\(", ffi.split("api! {")[1].split("}")[0], re.M)
        if not required or any(not re.search(r"\bmpv_" + n + r"\b", exports) for n in required):
            raise ValueError("Missing mpv exports")
    return dict(file=path.name, sha256=digest(path), imports=imports, machine="AMD64 PE32+")


SDK_URL = "https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df/libmpv.zip"


def prepare(work, fetch):
    from license_audit import BACKUP
    path = TARGET / "audit/libmpv.zip"
    if not path.exists() and (BACKUP / "libmpv.zip").exists():
        path = BACKUP / "libmpv.zip"
    url = os.getenv("MINFRAME_SDK_URL")
    if (fetch and not path.exists() or os.getenv("GITHUB_ACTIONS") == "true") and url != SDK_URL:
        raise ValueError("Set MINFRAME_SDK_URL to the approved SDK release asset. See docs/RELEASE.md")
    if os.getenv("GITHUB_ACTIONS") == "true":
        from release_guard import sdk_review
        sdk_review()
    archive = obtain(path, url, VERIFY["ARCHIVE"], fetch)
    sdk = work / "sdk"
    with zipfile.ZipFile(archive) as z:
        for name, pin in VERIFY["PINS"].items():
            checked(Path(z.extract(name, sdk)), pin)
    run("pwsh", "-NoProfile", "-File", ROOT / "scripts/stage.ps1", "-Dll", sdk / VERIFY["DLL"])
    run("python", ROOT / "scripts/verify-engine.py", "--sdk", sdk, "--archive", archive)
    archive = obtain(TARGET / "nsis-amd64.exe",
        f"https://github.com/negrutiu/nsis/releases/download/v{NSIS}/nsis-{NSIS}-negrutiu-amd64.exe",
        NSIS_HASH, fetch)
    pe(archive)
    tools = work / "nsis"
    run(Path(os.environ["ProgramFiles"]) / "7-Zip/7z.exe", "x", f"-o{tools}", archive,
        *(name.replace("/", "\\") for name in NSIS_FILES))
    for name, pin in NSIS_FILES.items():
        path = checked(tools / name, pin)
        if name.startswith("Bin/") or name.endswith("unicode"):
            pe(path)
    return sdk, tools


def sign(path):
    cert = os.getenv("MINFRAME_SIGN_SHA1")
    if cert:
        if not re.fullmatch("[0-9A-Fa-f]{40}", cert):
            raise ValueError("Invalid signing certificate thumbprint")
        sdk = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
        tool = max(sdk.glob("10.*/x64/signtool.exe"))
        run(tool, "sign", "/sha1", cert, "/fd", "SHA256", "/tr", "http://timestamp.digicert.com",
            "/td", "SHA256", path)
        run(tool, "verify", "/pa", path)


def host(work, tools, stage, dest, maintenance, dump):
    bundle = work / ("maintenance" if maintenance else "setup")
    bundle.mkdir()
    engine = bundle / "engine.exe"
    types = bundle / "types.nsh"
    extensions = "mkv mp4 mov avi webm m4v ts m2ts mts mpg mpeg wmv flv ogv vob 3gp flac wav mp3 m4a ogg opus"
    types.write_text("".join(f"!insertmacro Media {ext}\n" for ext in extensions.split()))
    env = dict(os.environ, MF_STAGE=str(stage), MF_OUT=str(engine), MF_VERSION=VERSION,
               MF_NUMERIC=VERSION.split("-")[0] + ".0", MF_TYPES=str(types), NSISDIR=str(tools))
    run(tools / "Bin/makensis.exe", "/NOCONFIG", "/V2", "/WX",
        *(["/DMAINTENANCE"] if maintenance else []), ASSETS / "engine.nsi", env=env)
    sign(engine)
    info = [audit(engine, dump)]
    hashes = "" if maintenance else "".join(f'("{p.name}","{digest(p)}"),' for p in sorted(stage.iterdir()))
    (bundle / "bundle.rs").write_text(
        f'const REMOVE:bool={str(maintenance).lower()};\nconst ENGINE:&[u8]=include_bytes!(r"{engine}");\n'
        f'const HASHES:&[(&str,&str)]=&[{hashes}];\n', encoding="utf8")
    run("cargo", "build", "--locked", "--release", "--target", TRIPLE, "-p", "minframe-setup",
        env=dict(os.environ, MINFRAME_BUNDLE=str(bundle)))
    shutil.copyfile(BIN / "minframe-setup.exe", dest)
    sign(dest)
    info.append(audit(dest, dump))
    return info


def package(work, dest, args):
    sdk, tools = prepare(work, args.fetch)
    dump = dumpbin()
    stage = work / "payload"
    stage.mkdir()
    for name in ("minframe.exe", "libmpv-2.dll"):
        shutil.copyfile(BIN / name, stage / name)
    sign(stage / "minframe.exe")
    checked(stage / "libmpv-2.dll", VERIFY["PINS"]["libmpv-2.dll"])
    for name in ("LICENSE.LGPL", "build-details.md"):
        shutil.copyfile(sdk / name, stage / name)
    shutil.copyfile(ASSETS / "NOTICE.txt", stage / "NOTICE.txt")
    shutil.copyfile(tools / "COPYING", stage / "NSIS-COPYING.txt")
    from license_audit import app_source, bundle
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "ARTWORK.md"):
        shutil.copyfile(ROOT / name, stage / name)
    shutil.copyfile(ROOT / "docs/LIBRARY-REPLACEMENT.md", stage / "LIBRARY-REPLACEMENT.md")
    shutil.copyfile(ASSETS / "sdk-audit.json", stage / "sdk-audit.json")
    evidence = json.loads((stage / "sdk-audit.json").read_bytes())
    if evidence["sdk_sha256"] != VERIFY["ARCHIVE"] or any(
            evidence["members"][key] != pin for key, pin in VERIFY["PINS"].items()):
        raise ValueError("SDK audit does not match pins")
    packages, archives = bundle(stage)
    inventory = dict(version=VERSION, rust=packages, sdk_review=evidence["status"],
                     licenses_sha256=digest(stage / "LICENSES.zip"),
                     native=[audit(stage / n, dump) for n in ("minframe.exe", "libmpv-2.dll")],
                     nsis=NSIS, nsis_sha256=NSIS_HASH, libmpv_archive=VERIFY["ARCHIVE"])
    (stage / "dependencies.json").write_text(json.dumps(inventory, indent=2), encoding="utf8")
    dest.mkdir(exist_ok=True)
    if args.release and (inventory.get("sdk_review") != "approved" or any(dest.iterdir())):
        raise ValueError("Release requires an approved SDK and empty distribution directory")
    portable = dest / f"{NAME}-portable.zip"
    setup = dest / f"{NAME}-setup.exe"
    with zipfile.ZipFile(portable, "w", zipfile.ZIP_DEFLATED) as z:
        for p in sorted(stage.iterdir()):
            z.write(p, p.name)
        z.write(ASSETS / "PORTABLE.txt", "PORTABLE.txt")
        z.writestr("MinFrame.portable", "Data\n")
    (stage / "MinFrame.install").write_bytes(b"DDRMin.MinFrame/1")
    inventory["maintenance"] = host(work, tools, stage, stage / "Uninstall.exe", True, dump)
    inventory["setup"] = host(work, tools, stage, setup, False, dump)
    inventory["revision"] = output("git", "rev-parse", "HEAD").strip()
    inventory["dirty"] = bool(output("git", "status", "--porcelain"))
    if args.release and inventory["dirty"]:
        raise ValueError("Release requires a clean checkout")
    report = dest / "inventory.json"
    report.write_text(json.dumps(inventory, indent=2), encoding="utf8")
    source = dest / f"{NAME}-source.zip"
    app_source(source, archives)
    files = [setup, portable, source, report]
    if args.release:
        from release_guard import check_native_source, sdk_review
        native = obtain(ROOT / "native/sdk-mpv-5338090df/libmpv-source.zip",
                        SDK_URL.replace("libmpv.zip", "libmpv-source.zip"), sdk_review(), args.fetch)
        check_native_source(native)
        files.append(dest / native.name)
        shutil.copyfile(native, files[-1])
    sums = "".join(f"{digest(p)}  {p.name}\n" for p in files)
    (dest / "SHA256SUMS.txt").write_text(sums, encoding="ascii")
    print(sums)


if __name__ == "__main__":
    os.chdir(ROOT)
    parser = argparse.ArgumentParser()
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--release", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-(dev|alpha|beta|rc)(?:\.\d+)?)?", VERSION):
        raise ValueError("Invalid release version")
    if args.release:
        from release_guard import approve
        approve()
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        package(Path(folder), TARGET / "dist", args)
