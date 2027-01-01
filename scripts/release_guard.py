"""Fail closed before staging a release. Approval is reviewed in source control."""
import argparse
import hashlib
import json
import re
import zipfile
import os
import subprocess
from package_windows import ASSETS, ROOT, VERSION, NSIS_HASH, VERIFY, digest, output


def source(dry_run=None):
    ref = os.environ.get("GITHUB_REF_NAME")
    kind = os.environ.get("GITHUB_REF_TYPE")
    tag = ref if dry_run is None else dry_run
    if os.environ.get("GITHUB_REPOSITORY") != "DDRMin/MinFrame":
        raise SystemExit("Expected the upstream MinFrame repository")
    if dry_run is not None:
        if (kind, ref, os.environ.get("GITHUB_EVENT_NAME")) != ("branch", "main", "workflow_dispatch"):
            raise SystemExit("Dry runs require manual dispatch on main")
    elif kind != "tag":
        raise SystemExit("Expected a release tag")
    if tag != "v" + VERSION or not os.environ.get("GITHUB_SHA"):
        raise SystemExit("Tag must equal the Cargo workspace version prefixed by v")
    if dry_run is None and os.environ.get("GITHUB_REF_PROTECTED") != "true":
        raise SystemExit("Release requires a protected tag")
    head = output("git", "rev-parse", "HEAD").strip()
    expected = "origin/main" if dry_run is not None else f"refs/tags/{tag}^{{commit}}"
    if head != os.environ["GITHUB_SHA"] or head != output("git", "rev-parse", expected).strip():
        raise SystemExit("Unexpected source revision")
    subprocess.run(["git", "merge-base", "--is-ancestor", head, "origin/main"], check=True)
    if output("git", "status", "--porcelain"):
        raise SystemExit("Release checkout has local changes")


def notice_digest():
    h = hashlib.sha256()
    for p in sorted((ROOT / "LICENSES").rglob("*"), key=lambda p: p.as_posix()):
        if p.is_file():
            h.update(p.relative_to(ROOT).as_posix().encode() + b"\0" + bytes.fromhex(digest(p)))
    return h.hexdigest()


def sdk_review():
    audit = json.loads((ASSETS / "sdk-audit.json").read_bytes())
    if audit.get("status") != "approved" or audit.get("sdk_sha256") != VERIFY["ARCHIVE"]:
        raise SystemExit("SDK redistribution blocked. See docs/NATIVE-AUDIT.md")
    review = json.loads((ASSETS / "sdk-approval.json").read_bytes())
    expected = dict(reviewer="DDRMin", archive=VERIFY["ARCHIVE"], audit=digest(ASSETS / "sdk-audit.json"),
                    evidence=digest(ASSETS / "sdk-review.md"), licenses=notice_digest())
    if any(review.get(k) != v for k, v in expected.items()):
        raise SystemExit("Stale SDK review")
    for field in ("all_members", "linked_sources", "licenses_compatible", "relink_test", "isa_baseline"):
        if review.get(field) is not True:
            raise SystemExit(f"Unresolved SDK check {field}")
    if not re.fullmatch("[a-f0-9]{64}", review.get("source_sha256", "")):
        raise SystemExit("Missing reviewed native source hash")
    return review["source_sha256"]


SOURCE_DOCS = ("BUILD.md", "RELINK.md", "NOTICES.md", "SOURCES.json")


def check_native_source(path):
    if digest(path) != sdk_review():
        raise SystemExit("Native source hash mismatch")
    with zipfile.ZipFile(path) as z:
        names = set()
        files = set()
        for entry in z.infolist():
            name = entry.filename.removesuffix("/")
            if (name.casefold() in names or "\\" in name or ":" in name or
                    any(not part or part.endswith((" ", ".")) or part.lower() == "incomplete.txt"
                        for part in name.split("/")) or (entry.external_attr >> 16) & 0o170000 == 0o120000):
                raise SystemExit("Unsafe, duplicate or partial native source")
            names.add(name.casefold())
            if not entry.is_dir():
                files.add(name)
        for name in SOURCE_DOCS:
            if name not in files:
                raise SystemExit(f"Missing native evidence {name}")
            if not z.read(name).strip():
                raise SystemExit(f"Empty native evidence {name}")
        record = json.loads(z.read("SOURCES.json"))
        pins = record.get("files")
        if (record.get("sdk_sha256") != VERIFY["ARCHIVE"] or not isinstance(pins, dict)
                or set(pins) != files.difference(SOURCE_DOCS)):
            raise SystemExit("Native source inventory mismatch")
        for prefix in ("sources/", "build/", "licenses/"):
            if not any(n.startswith(prefix) and z.getinfo(n).file_size for n in pins):
                raise SystemExit(f"Missing native payload under {prefix}")
        for name, pin in pins.items():
            with z.open(name) as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != pin:
                    raise SystemExit(f"Wrong native payload hash for {name}")


def check_sdk(path):
    sdk_review()
    if path.name != "libmpv.zip" or digest(path) != VERIFY["ARCHIVE"]:
        raise SystemExit("Unexpected SDK")
    members = json.loads((ASSETS / "sdk-audit.json").read_bytes())["members"]
    with zipfile.ZipFile(path) as archive:
        if sorted(archive.namelist()) != sorted(members):
            raise SystemExit("SDK member inventory mismatch")
        for name, pin in members.items():
            with archive.open(name) as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != pin:
                    raise SystemExit(f"Unexpected SDK member {name}")
    check_native_source(path.with_name("libmpv-source.zip"))


# The owner waived two environment tests for the first beta only. Never
# represent a waiver as a passing test, or apply it to a different DLL.
BETA_DLL = "bc2bd6489ac7fdaa8dbea2313cdecee743cf2df1f05598ae678d3abcc5a649d1"
BETA_NOTICE = "Physical HDR and clean Windows VM qualification were skipped for this beta."


def check_qualification(record, notice):
    for field in ("redistribution", "source_and_relinking", "isa_baseline", "playback"):
        if record.get(field) is not True:
            raise SystemExit(f"Unresolved release check {field}")
    if record.get("offline_vm") is True:
        return
    if not (VERSION == "0.1.1-beta.1" and record.get("reviewer") == "DDRMin"
            and VERIFY["PINS"]["libmpv-2.dll"] == BETA_DLL
            and record.get("offline_vm") == "skipped" and record.get("physical_hdr") == "skipped"
            and record.get("local_install_and_upgrade") is True and BETA_NOTICE in notice):
        raise SystemExit("Unresolved release check offline_vm")
    print(BETA_NOTICE)


def approve():
    path = ASSETS / "approval.json"
    if not path.is_file():
        raise SystemExit("Redistribution blocked. Missing reviewed packaging/windows/approval.json. See docs/RELEASE.md.")
    record = json.loads(path.read_text(encoding="utf8"))
    native_source = sdk_review()
    pins = {"version": VERSION, "reviewer": "DDRMin", "mpv": VERIFY["ARCHIVE"], "nsis": NSIS_HASH,
            "cargo_lock": digest(ROOT / "Cargo.lock"), "notice": digest(ASSETS / "NOTICE.txt"),
            "license": digest(ROOT / "LICENSE"), "licenses": notice_digest(),
            "third_party": digest(ROOT / "THIRD_PARTY_NOTICES.md"),
            "replacement": digest(ROOT / "docs/LIBRARY-REPLACEMENT.md"),
            "artwork_terms": digest(ROOT / "ARTWORK.md"), "native_source": native_source,
            "sdk_approval": digest(ASSETS / "sdk-approval.json"),
            "playing": digest(ROOT / "apps/windows/playing.ico"),
            "paused": digest(ROOT / "apps/windows/paused.ico"),
            "png": digest(ROOT / "Frosted Glass Play Button.png"),
            "evidence": digest(ASSETS / "review.md"), "artwork": digest(ROOT / "apps/windows/minframe.ico")}
    for field, expected in pins.items():
        if record.get(field) != expected:
            raise SystemExit(f"Distribution review missing or stale for {field}")
    notice = (ASSETS / "NOTICE.txt").read_text(encoding="utf8")
    check_qualification(record, notice)
    if "Local evaluation build" in notice:
        raise SystemExit("Replace development notices before distribution")
    for required in (f"https://github.com/DDRMin/MinFrame/releases/tag/v{VERSION}",
                     f"MinFrame-{VERSION}-windows-x64-source.zip", "libmpv-source.zip"):
        if required not in notice:
            raise SystemExit(f"Missing release source reference {required}")


if __name__ == "__main__":
    from pathlib import Path
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sdk", type=Path, help="Check a local SDK and its sibling libmpv-source.zip")
    mode.add_argument("--dry-run", metavar="TAG", help="Validate a proposed release on main")
    args = parser.parse_args()
    if args.sdk:
        check_sdk(args.sdk)
    else:
        source(args.dry_run)
        approve()
