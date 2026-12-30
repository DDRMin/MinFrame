"""Compare locked crates against the actual source archives and preserved license texts."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import tarfile
import tomllib
import zipfile

from package_windows import ROOT, TRIPLE, checked, output

LICENSES = ROOT / "LICENSES"
BACKUP = ROOT / "native/sdk-mpv-5338090df"
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
ALLOWED = {"MIT", "MIT OR Apache-2.0", "Apache-2.0 OR MIT", "MIT/Apache-2.0",
           "(MIT OR Apache-2.0) AND Unicode-3.0"}


def crates(archive):
    """Read only regular source members. Preserve upstream bytes and names."""
    with tarfile.open(archive) as t:
        prefix = archive.stem + "/"
        package = tomllib.loads(t.extractfile(prefix + "Cargo.toml").read().decode())["package"]
        if package["name"] + "-" + package["version"] != archive.stem:
            raise ValueError(f"Wrong manifest in {archive.name}")
        texts = {}
        for m in t:
            name = m.name.removeprefix(prefix)
            if (m.isfile() and "/" not in name and
                    name.lower().startswith(("license", "licence", "copying", "notice", "copyright"))):
                texts[name] = t.extractfile(m).read()
        return package, texts


def inventory(refresh=False):
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    meta = json.loads(output("cargo", "metadata", "--locked", "--offline", "--format-version",
                             "1", "--filter-platform", TRIPLE))
    active = {(p["name"], p["version"]) for p in meta["packages"] if p["source"]}
    local = [p for p in meta["packages"] if not p["source"]]
    if any(p["license"] != "GPL-3.0-or-later" for p in local):
        raise ValueError("Review application licensing")
    direct = {d["name"] for p in local for d in p["dependencies"]}
    cache = Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")) / "registry/cache"
    records, archives, expected = [], [], {}
    for p in lock:
        if "source" not in p:
            continue
        if p["source"] != REGISTRY:
            raise ValueError("Review changed Cargo source")
        name = p["name"] + "-" + p["version"]
        file = name + ".crate"
        path = next(cache.glob("*/" + file), BACKUP / "evidence" / file)
        checked(path, p["checksum"])
        manifest, texts = crates(path)
        if manifest.get("license") not in ALLOWED or not texts:
            raise ValueError(f"Review licenses for {name}")
        notices = {}
        for filename, data in texts.items():
            rel = name + "/" + filename
            expected[rel] = data
            notices[rel] = hashlib.sha256(data).hexdigest()
        kind = "direct" if p["name"] in direct else "transitive"
        if (p["name"], p["version"]) not in active:
            kind = "lock-only"
        records.append(dict(name=p["name"], version=p["version"], kind=kind,
                            sha256=p["checksum"], license=manifest["license"], notices=notices,
                            source=f"https://static.crates.io/crates/{p['name']}/{file}"))
        archives.append(path)
    expected["inventory.json"] = (json.dumps(records, indent=2) + "\n").encode()
    folder = LICENSES / "rust"
    for name, data in expected.items():
        path = folder / name
        if refresh:
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(data)
        if path.read_bytes() != data:
            raise ValueError(f"Changed license evidence {name}")
    if {p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()} != set(expected):
        raise ValueError("Stale crate notices")
    return records, archives


def bundle(stage):
    records, archives = inventory()
    rust = Path(output("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
    with zipfile.ZipFile(stage / "LICENSES.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for p in sorted(LICENSES.rglob("*")):
            if p.is_file():
                z.write(p, p.relative_to(ROOT).as_posix())
        for p in [rust / "COPYRIGHT-library.html", *sorted((rust / "licenses").glob("*.txt"))]:
            z.write(p, "rust-toolchain/" + p.relative_to(rust).as_posix())
        z.writestr("rust-toolchain/version.txt", output("rustc", "-vV"))
    with (stage / "Rust-licenses.txt").open("wb") as f:
        for item in records:
            for rel in item["notices"]:
                f.write(f"\n{rel} ({item['license']})\n".encode())
                f.write((LICENSES / "rust" / rel).read_bytes())
    return records, archives


def app_source(path, archives):
    # Include the working tree's actual inputs even for local builds with new modules.
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        files = output("git", "ls-files", "-z", "--cached",
                       "--", ".cargo/config.toml", "apps", "crates", "profiles", "packaging",
                       "scripts", "LICENSES", "docs", ".github/workflows", "Cargo.toml", "Cargo.lock",
                       "LICENSE", "README.md", "THIRD_PARTY_NOTICES.md", "ARTWORK.md",
                       "rust-toolchain.toml", "Frosted Glass Play Button.png", ".gitattributes")
        extra = output("git", "ls-files", "-z", "--others", "--exclude-standard",
                       "--", "apps/**/*.rs", "crates/**/*.rs")
        for name in sorted(set((files + extra).split("\0")) - {""}):
            src = ROOT / name
            if src.is_symlink() or src.suffix.lower() in {".dll", ".exe", ".pdb", ".key", ".pem"}:
                raise ValueError(f"Unexpected source input {name}")
            z.write(src, "MinFrame/" + name)
        if not {"MinFrame/LICENSE", "MinFrame/THIRD_PARTY_NOTICES.md", "MinFrame/ARTWORK.md",
                "MinFrame/Cargo.lock", "MinFrame/scripts/package_windows.py",
                "MinFrame/packaging/windows/sdk-audit.json"}.issubset(z.namelist()):
            raise ValueError("Missing tracked distribution sources")
        for archive in archives:
            z.write(archive, "crates-io/" + archive.name, compress_type=zipfile.ZIP_STORED)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--refresh", action="store_true", help="Regenerate for manual review")
    os.chdir(ROOT)
    records, _ = inventory(parser.parse_args().refresh)
    print(f"Verified {len(records)} locked registry crates and their notices")
