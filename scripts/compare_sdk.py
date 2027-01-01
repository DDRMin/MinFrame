"""Private A/B using an explicitly reviewed hash and the player's user-library mechanism."""
import argparse
import csv
from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import winreg

from package_windows import BIN, ROOT, TARGET, VERIFY, audit, checked, digest, dumpbin
import qualification
import startup
import timing
from user_libmpv import KEY
from validate import OUT, summarize


@contextmanager
def local_review(dll, pin):
    # Never replace an existing user decision, even for the same content.
    with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, KEY, 0,
                            winreg.KEY_QUERY_VALUE | winreg.KEY_SET_VALUE) as key:
        try:
            winreg.QueryValueEx(key, pin)
        except FileNotFoundError:
            pass
        else:
            raise ValueError("Digest already approved, leave existing settings intact")
        tool = ROOT / "scripts/user_libmpv.py"
        path = "\\\\?\\" + str(dll.resolve(strict=True))
        subprocess.run([sys.executable, tool, "--approve", dll, "--sha256", pin], check=True)
        try:
            yield
        finally:
            if winreg.QueryValueEx(key, pin) == (path, winreg.REG_SZ):
                winreg.DeleteValue(key, pin)
            else:
                raise RuntimeError("Library approval changed during test, check it manually")


def smoke(exe, log, profile):
    with log.open("xb") as f:
        subprocess.run([exe, "--smoke", "--profile", profile, OUT / "vp9.mkv"],
                       stderr=f, check=True, timeout=35)
    text = log.read_text(encoding="utf8")
    seek = re.search(r"event=seek_restart latency_us=(\d+) confirmed=true", text)
    if not seek or "event=eof " not in text:
        raise ValueError(log)
    return int(seek[1])


def trial(exe, cases):
    folder = exe.parent
    args = ["pwsh", "-NoProfile", "-CommandWithArgs",
            "./scripts/soak.ps1 -TrialDirectory $args[0] -Label play -Cases $args[1..($args.Count-1)]",
            folder, *cases]
    subprocess.run(args, cwd=ROOT, check=True, timeout=300)
    qualification.BASE = folder
    samples, playback = qualification.process("play")
    # Some drivers return huge positive values even with valid PDH status.
    # Keep raw rows, but don't publish those as an engine percentage.
    with (folder / "play.csv").open(encoding="utf-8-sig") as source:
        raw = list(csv.DictReader(source))
    unavailable = [key for key in ("codec", "decode", "render", "compute", "copy")
                   if any(r[key] and not 0 <= float(r[key]) <= 100 for r in raw)]
    for row in samples:
        for key in unavailable:
            row[key] = None
    if [item["filename"] for item in playback] != [case + ".mkv" for case in cases]:
        raise ValueError("Unexpected sequence")
    return dict(samples=samples, playback=playback, invalid_counters=unavailable)


def desktop(exe):
    """Run the existing owner-window tests and signed PresentMon on a short 4K60 clip."""
    import keys
    import ui_dialogs

    folder = exe.parent
    keys.BIN = ui_dialogs.BIN = exe
    keys.BENCH = ui_dialogs.BENCH = folder
    keys.main()
    ui_dialogs.main()
    monitor = Path(os.environ["ProgramFiles"]) / "AMD/CNext/CNext/PresentMon-x64.exe"
    subprocess.run(["pwsh", "-NoProfile", "-File", ROOT / "scripts/check-x64.ps1", monitor], check=True)
    subprocess.run(["pwsh", "-NoProfile", "-CommandWithArgs",
                    "$s=Get-AuthenticodeSignature -LiteralPath $args[0]; "
                    "if ($s.Status -ne 'Valid' -or $s.SignerCertificate.Subject -notlike "
                    "'CN=Advanced Micro Devices,*') { throw 'Unexpected PresentMon signature' }",
                    monitor], check=True)
    log = folder / "present.log"
    trace = folder / "present.csv"
    with log.open("xb") as f, subprocess.Popen(
            [exe, "--diagnostics", OUT / "hevc60.mkv"], stderr=f,
            env=dict(os.environ, LOCALAPPDATA=str(folder / "prefs"))) as proc:
        try:
            # Keep this test window visible without activating it. An occluded
            # surface otherwise gives ETW no useful display intervals.
            keys.wait_for(proc, log, "event=restart")
            w = keys.w
            position = keys.ui.SetWindowPos
            position.argtypes = [w.HWND, w.HWND, w.INT, w.INT, w.INT, w.INT, w.UINT]
            if not position(keys.owned_window(proc), -1, 0, 0, 0, 0, 0x13):
                raise RuntimeError("Unable to show the timing window")
            subprocess.run([monitor, "--process_id", str(proc.pid), "--session_name", f"SDK-{proc.pid}",
                            "--timed", "15", "--terminate_after_timed", "--terminate_on_proc_exit",
                            "--no_track_input", "--no_console_stats", "--v1_metrics", "--output_file", trace],
                           timeout=25, check=True)
            if proc.wait(timeout=5):
                raise RuntimeError("Timing playback failed")
        finally:
            if proc.poll() is None:
                proc.kill()
    stream, = summarize(log)
    with trace.open(encoding="utf-8-sig") as f:
        rows = list(csv.DictReader(f))
    if {r["ProcessID"] for r in rows} != {str(proc.pid)}:
        raise ValueError("Wrong PresentMon PID")
    try:
        return timing.analyze("hevc60", rows, float(stream["container-fps"]))
    except ValueError as exc:
        if not str(exc).startswith(("Insufficient trace", "No displayed frames")):
            raise
        # Occlusion can leave only the final visible present. Preserve that
        # failure separately from the cadence at which the app submitted.
        return dict(display_unavailable=str(exc), captured=len(rows),
                    displayed=sum(r["Dropped"] == "0" for r in rows),
                    submission_ms_p50_p95_p99=timing.percentiles(
                        float(r["msBetweenPresents"]) for r in rows))


def compare(candidate, pin, pairs, sustained, desktop_only):
    work = Path(tempfile.mkdtemp(prefix="sdk-ab-", dir=TARGET))
    print(work, flush=True)
    cases = ["avc", "main10", "hdr10", "hlg", "av1", "vp9", "software", "hevc60"]
    if sustained:
        cases.append("hevc60-long")
    record = dict(player=digest(BIN / "minframe.exe"), media={
        case: digest(OUT / (case + ".mkv")) for case in cases}, runs={})
    dll = "libmpv-2.dll"
    dump = dumpbin()
    for label, path, sha in [("A", BIN / dll, VERIFY["PINS"][dll]), ("B", candidate, pin)]:
        directory = work / label
        directory.mkdir()
        shutil.copyfile(BIN / "minframe.exe", directory / "minframe.exe")
        if not desktop_only:
            (directory / "MinFrame.portable").write_bytes(b"Data\n")
        shutil.copyfile(checked(path, sha), directory / dll)
        info = audit(checked(directory / dll, sha), dump)
        record["runs"][label] = dict(library=info, startup_ms=[], seek_us=[])
    report = work / "results.json"

    def save():
        report.write_text(json.dumps(record, indent=2), encoding="utf8")

    with local_review(work / "B" / dll, pin):
        if desktop_only:
            for label in "AB":
                record["runs"][label]["presentation"] = desktop(work / label / "minframe.exe")
                save()
            return
        for i in range(pairs):
            for label in ("AB" if i % 2 == 0 else "BA"):
                folder = work / label
                exe = folder / "minframe.exe"
                row = record["runs"][label]
                row["startup_ms"].append(startup.trial(exe, folder / f"start-{i}.log")[0])
                profile = ("balanced", "performance", "battery-saver")[i % 3]
                row["seek_us"].append(smoke(exe, folder / f"seek-{i}.log", profile))
                save()
        for label in "BA":
            record["runs"][label].update(trial(work / label / "minframe.exe", cases))
            save()
    print(report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--sha256", required=True, help="Explicit locally reviewed candidate digest")
    parser.add_argument("--pairs", type=int, default=6, choices=range(1, 31))
    parser.add_argument("--sustained", action="store_true")
    parser.add_argument("--desktop-only", action="store_true",
                        help="Instead run shortcut, dialog, export and AMD PresentMon trials")
    options = parser.parse_args()
    if not re.fullmatch("[a-f0-9]{64}", options.sha256) or options.sha256 == VERIFY["PINS"]["libmpv-2.dll"]:
        parser.error("Expected a distinct lowercase SHA-256")
    compare(options.candidate, options.sha256, options.pairs, options.sustained, options.desktop_only)
