"""Fail closed before staging a release. Approval is reviewed in source control."""
import json
import os
import subprocess
from package_windows import ASSETS, ROOT, VERSION, NSIS_HASH, VERIFY, digest, output


def source():
    tag = os.environ.get("GITHUB_REF_NAME")
    if os.environ.get("GITHUB_REPOSITORY") != "DDRMin/MinFrame" or os.environ.get("GITHUB_REF_TYPE") != "tag":
        raise SystemExit("Expected the upstream MinFrame version tag")
    if tag != "v" + VERSION or not os.environ.get("GITHUB_SHA"):
        raise SystemExit("Tag must equal the Cargo workspace version prefixed by v")
    head = output("git", "rev-parse", "HEAD").strip()
    if head != os.environ["GITHUB_SHA"] or head != output("git", "rev-parse", f"refs/tags/{tag}^{{commit}}").strip():
        raise SystemExit("Unexpected source revision")
    subprocess.run(["git", "merge-base", "--is-ancestor", head, "origin/main"], check=True)
    if output("git", "status", "--porcelain"):
        raise SystemExit("Release checkout has local changes")


def approve():
    path = ASSETS / "approval.json"
    if not path.is_file():
        raise SystemExit("Redistribution blocked. Missing reviewed packaging/windows/approval.json. See docs/RELEASE.md.")
    record = json.loads(path.read_text(encoding="utf8"))
    pins = {"version": VERSION, "reviewer": "DDRMin", "mpv": VERIFY["ARCHIVE"], "nsis": NSIS_HASH,
            "cargo_lock": digest(ROOT / "Cargo.lock"), "notice": digest(ASSETS / "NOTICE.txt"),
            "license": digest(ASSETS / "approved-license.txt"),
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
    source()
    approve()
