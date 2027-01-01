"""Exercise a source modification with LLD's private reproduction archive."""
import json
from pathlib import Path
import subprocess
import tarfile

from collect import DLL, OUT, audit, digest, dumpbin, inventory_link


def relink():
    evidence = json.loads(Path("private/sdk-audit.json").read_bytes())
    archive = OUT / "mpv-link.tar"
    if digest(archive) != evidence["lld_repro_sha256"] or digest(DLL) != evidence["image"]["sha256"]:
        raise ValueError("Original build changed")
    folder = Path("relink")
    folder.mkdir()
    inventory = inventory_link()
    with tarfile.open(archive) as t:
        t.extractall(folder, filter="data")
    for name, sha in inventory.items():
        if digest(folder / name) != sha:
            raise ValueError(name)
    root = folder / "mpv-link"
    library, = root.rglob("libfreetype.a")
    # Meson absorbed zlib in this archive. Confirm which copy the linker used.
    if "libfreetype:zutil.c.obj" not in (OUT / "mpv.map").read_text(errors="replace"):
        raise ValueError("Recheck link order for zutil.c")
    source = Path("mpv/subprojects/zlib/zutil.c")
    marker = "MinFrame-local-relink-test"
    changed = folder / "zutil.c"
    changed.write_text(source.read_text().replace("return ZLIB_VERSION;",
                                                 f'return ZLIB_VERSION "-{marker}";'))
    obj = folder / "zutil.c.obj"
    subprocess.run(["clang", "-c", changed, "-I", source.parent, "-std=c11", "-O3",
                    "-march=x86-64", "-fms-runtime-lib=static", "-D_FILE_OFFSET_BITS=64",
                    "-o", obj], check=True)
    subprocess.run(["llvm-ar", "r", library, obj], check=True)
    with (folder / "relink.log").open("xb") as f:
        subprocess.run(["lld-link", "@response.txt"], cwd=root, stdout=f,
                       stderr=subprocess.STDOUT, check=True)
    rebuilt = root / "mpv-2.dll"
    if marker.encode() not in rebuilt.read_bytes() or marker.encode() in DLL.read_bytes():
        raise ValueError("Modification did not reach the DLL")
    target = folder / "libmpv-2.dll"
    rebuilt.rename(target)
    print(audit(target, dumpbin()))


if __name__ == "__main__":
    relink()
