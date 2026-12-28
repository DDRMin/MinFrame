"""Measure key dispatch through commit on four short 4K60 HEVC playbacks."""
import csv
import os
import re
import statistics
import subprocess
import time
from keys import BIN, OUT, BENCH, owned_window, ui, wait_for

def main():
    prefs = BENCH / f"latency-{os.getpid()}" / "MinFrame"
    prefs.mkdir(parents=True)
    with (BENCH / "ui-latency.csv").open("w", newline="") as dest:
        out = csv.writer(dest)
        out.writerow(["trial", "motion", "index", "action", "dispatch_us", "vo_drops", "decoder_drops"])
        for trial, motion in enumerate([1, 3, 3, 1], 1):
            (prefs / "appearance.toml").write_text(
                f"version=1\n[choices]\nmotion={motion}\nvisibility=1", encoding="utf8")
            log = prefs.parent / f"{trial}.log"
            with log.open("wb") as stream, subprocess.Popen(
                [BIN, "--diagnostics", OUT / "hevc60.mkv"], stderr=stream,
                env={**os.environ, "LOCALAPPDATA": str(prefs.parent)}
            ) as proc:
                try:
                    wait_for(proc, log, "effective=Some(Frosted)")
                    hwnd = owned_window(proc)
                    for i in range(8):
                        time.sleep(.5)
                        if proc.poll() is not None or not ui.PostMessageW(hwnd, 0x100, 27 if i % 2 else 0x5d, 0):
                            raise RuntimeError("Test player unavailable")
                    if proc.wait(timeout=15) != 0:
                        raise RuntimeError("4K60 playback failed")
                finally:
                    if proc.poll() is None:
                        proc.kill()
            text = log.read_text(encoding="utf8")
            assert "overlay_retry" not in text and "invalid_preferences" not in text
            times = [int(v) for v in re.findall(r"event=ui_commit message=256 latency_us=(\d+)", text)]
            assert len(times) == 8 and text.count("event=action id=Menu(More)") == 4
            drops = re.search(r"event=eof .* drops=Some\((\d+)\) decoder_drops=Some\((\d+)\)", text)
            assert drops
            mode = "full" if motion == 1 else "off"
            for i, value in enumerate(times):
                out.writerow([trial, mode, i, "close" if i % 2 else "open", value, *drops.groups()])
            print(mode, "open median us", statistics.median(times[::2]), "drops", drops.groups(), flush=True)

if __name__ == "__main__":
    main()
