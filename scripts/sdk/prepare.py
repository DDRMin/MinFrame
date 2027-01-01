"""Verify all input snapshots before unpacking any source."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

HERE = Path(__file__).resolve().parent
CACHE = HERE.parents[1] / "native/inputs"
PINS = json.loads((HERE / "sources.json").read_bytes())


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def verify(cache, fetch=False):
    for name, pin in PINS.items():
        path = cache / (name + ".tar.gz")
        if fetch and not path.exists():
            cache.mkdir(parents=True, exist_ok=True)
            temp = path.with_suffix(".part")
            subprocess.run(["curl.exe", "--proto", "=https", "-fsSL", "--retry", "3",
                            "-o", temp, pin["url"]], check=True)
            if digest(temp) != pin["sha256"]:
                raise ValueError(f"Wrong download digest for {name}")
            temp.rename(path)
        if digest(path) != pin["sha256"]:
            raise ValueError(f"Wrong source digest for {name}")
        with tarfile.open(path) as archive:
            if archive.pax_headers.get("comment") != pin["revision"]:
                raise ValueError(f"Wrong archive revision for {name}")


def location(name):
    if name == "mpv":
        return "mpv"
    if name in ("glslang", "SPIRV-Tools", "SPIRV-Headers"):
        return "shaderc/third_party/" + name.lower()
    if name in ("shaderc", "spirv-cross"):
        return name
    if name in ("fast_float", "jinja", "markupsafe", "Vulkan-Headers"):
        return "mpv/subprojects/libplacebo/3rdparty/" + name
    return "mpv/subprojects/" + name


def unpack(work, cache):
    for name in PINS:
        dest = work / location(name)
        dest.mkdir(parents=True, exist_ok=True)
        if any(dest.iterdir()):
            raise ValueError(f"Need an empty directory for {name}")
        subprocess.run(["tar.exe", "-xf", cache / (name + ".tar.gz"),
                        "--strip-components=1", "--exclude=*/CLAUDE.md", "--exclude=*/AGENTS.md", "-C", dest], check=True)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--fetch", action="store_true")
    ap.add_argument("--work", type=Path)
    args = ap.parse_args()
    verify(CACHE, args.fetch)
    if args.work:
        unpack(args.work, CACHE)
