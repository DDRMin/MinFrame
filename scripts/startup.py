"""Paired launches for the reviewed Phase 2 export and current release."""
import csv
import re
import subprocess
from statistics import median
from keys import owned_window, ui, wait_for
from validate import BIN, OUT, ROOT
from timing import percentiles

BASE = ROOT / "target/phase3"
REFERENCE = BASE / "baseline" / BIN.relative_to(ROOT)


def trial(exe, log):
    with log.open("wb") as dest, subprocess.Popen([exe, OUT / "avc.mkv"], stderr=dest) as proc:
        try:
            wait_for(proc, log, "event=restart ")
            if not ui.PostMessageW(owned_window(proc), 0x10, 0, 0):
                raise RuntimeError("WM_CLOSE failed")
            if proc.wait(timeout=10) != 0:
                raise RuntimeError("Shutdown failed")
        finally:
            if proc.poll() is None:
                proc.kill()
    match = re.search(r'event=restart elapsed_ms=(\d+) open_ms=(\d+) hwdec=Some\("d3d11va"\) ao=Some\("wasapi"\)',
                      log.read_text(encoding="utf8"))
    if not match:
        raise ValueError(log)
    return tuple(map(int, match.groups()))


def main():
    builds = [("phase2", REFERENCE), ("phase3", BIN)]
    for _, exe in builds:
        subprocess.run(["pwsh", "-NoProfile", "-File", ROOT / "scripts/check-x64.ps1", exe], check=True)
    times = {name: [] for name, _ in builds}
    with (BASE / "startup.csv").open("w", newline="", encoding="utf8") as f:
        out = csv.writer(f)
        out.writerow(["pair", "build", "elapsed_ms", "open_ms"])
        for pair in range(1, 21):
            for name, exe in (builds if pair % 2 else builds[::-1]):
                elapsed, opened = trial(exe, BASE / f"{name}-{pair}.log")
                out.writerow([pair, name, elapsed, opened])
                f.flush()
                times[name].append(elapsed)
    for name, samples in times.items():
        print(name, "median", median(samples), "p95", percentiles(samples)[1])


if __name__ == "__main__":
    main()
