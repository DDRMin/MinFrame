"""Fail closed before staging a release. Approval is reviewed in source control."""
import argparse
import hashlib
import json
import re
import zipfile
import os
import subprocess
from package_windows import ASSETS, ROOT, VERSION, NSIS_HASH, VERIFY, digest, output


def source():
    tag = os.environ.get("GITHUB_REF_NAME")
    if os.environ.get("GITHUB_REPOSITORY") != "DDRMin/MinFrame" or os.environ.get("GITHUB_REF_TYPE") != "tag":
        raise SystemExit("Expected the upstream MinFrame version tag")
    if tag != "v" + VERSION or not os.environ.get("GITHUB_SHA"):
        raise SystemExit("Tag must equal the Cargo workspace version prefixed by v")
    if os.environ.get("GITHUB_REF_PROTECTED") != "true":
        raise SystemExit("Release requires a protected tag")
    head = output("git", "rev-parse", "HEAD").strip()
    if head != os.environ["GITHUB_SHA"] or head != output("git", "rev-parse", f"refs/tags/{tag}^{{commit}}").strip():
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


def check_native_source(path):
    if digest(path) != sdk_review():
        raise SystemExit("Native source hash mismatch")
    with zipfile.ZipFile(path) as z:
        if z.testzip() or "INCOMPLETE.txt" in z.namelist():
            raise SystemExit("Damaged or partial native source")
        for name in ("BUILD.md", "RELINK.md", "NOTICES.md", "SOURCES.json"):
            if not z.read(name).strip():
                raise SystemExit(f"Empty native evidence {name}")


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
    for field in ("redistribution", "source_and_relinking", "isa_baseline", "offline_vm", "playback"):
        if record.get(field) is not True:
            raise SystemExit(f"Unresolved release check {field}")
    if "Local evaluation build" in (ASSETS / "NOTICE.txt").read_text(encoding="utf8"):
        raise SystemExit("Replace development notices before distribution")


if __name__ == "__main__":
    from pathlib import Path
    parser = argparse.ArgumentParser()
    parser.add_argument("--sdk", type=Path, help="Check a local SDK and its sibling libmpv-source.zip")
    sdk = parser.parse_args().sdk
    if sdk:
        sdk_review()
        if sdk.name != "libmpv.zip" or digest(sdk) != VERIFY["ARCHIVE"]:
            raise SystemExit("Unexpected SDK")
        check_native_source(sdk.with_name("libmpv-source.zip"))
    else:
        source()
        approve()
