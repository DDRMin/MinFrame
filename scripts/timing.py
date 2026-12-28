"""Summarize single-chain PresentMon v1 ETW metrics. Keep PID and addresses local."""
import csv
import math
from collections import Counter
from validate import ROOT, summarize

BASE = ROOT / "target/phase3/timing"
CASES = ["avc", "main10", "hevc4k", "hdr10", "hlg", "avc60", "hevc60", "av160", "pq60"]


def percentiles(values):
    ordered = sorted(x for x in values if math.isfinite(x) and x > 0)
    return [round(ordered[math.ceil(p * len(ordered)) - 1], 4) if ordered else None
            for p in (.50, .95, .99)]


def analyze(name, rows, fps):
    # ETW may deliver out of order around a transition.
    rows = sorted(rows, key=lambda r: float(r["TimeInSeconds"]))
    if len({(r["ProcessID"], r["SwapChainAddress"]) for r in rows}) != 1:
        raise ValueError("Expected a single process and swap chain")
    # force-window creates idle presents before decoding starts. Preserve all
    # drops but anchor steady playback to the first and last displayed events.
    displayed = [float(r["TimeInSeconds"]) for r in rows if r["Dropped"] == "0"]
    if not displayed:
        raise ValueError(f"No displayed frames in {name}")
    start, end = displayed[0], displayed[-1]
    mid = [r for r in rows if start + .5 <= float(r["TimeInSeconds"]) <= end - .5]
    if len(mid) < 10:
        raise ValueError(f"Insufficient trace for {name}")
    visible = [r for r in mid if r["Dropped"] == "0"]
    result = dict(case=name, fps=fps, captured=len(rows),
                  all_dropped=sum(int(r["Dropped"]) for r in rows),
                  before_display=sum(float(r["TimeInSeconds"]) < start for r in rows),
                  middle=len(mid), middle_dropped=len(mid)-len(visible),
                  modes=str(dict(Counter(r["PresentMode"] for r in mid))))
    for key, group in [("msBetweenPresents", mid), ("msBetweenDisplayChange", visible),
                       ("msUntilRenderComplete", mid), ("msUntilDisplayed", visible)]:
        values = [float(r[key]) for r in group if r[key] not in ("", "NA")]
        for q, value in zip((50, 95, 99), percentiles(values)):
            result[f"{key}_p{q}"] = value
        if key == "msBetweenDisplayChange":
            result["display_intervals"] = sum(v > 0 for v in values)
            result["long_display_gaps"] = sum(v > 1500 / fps for v in values) if any(v > 0 for v in values) else None
    return result


def main():
    summary = []
    with (BASE / "intervals.csv").open("w", newline="", encoding="utf8") as f:
        keys = ["TimeInSeconds", "Dropped", "PresentMode", "msBetweenPresents",
                "msBetweenDisplayChange", "msUntilRenderComplete", "msUntilDisplayed"]
        out = csv.writer(f)
        out.writerow(["case", *keys])
        for name in CASES:
            stream, = summarize(BASE / (name + ".log"))
            with (BASE / (name + ".csv")).open(encoding="utf-8-sig") as source:
                rows = list(csv.DictReader(source))
            result = analyze(name, rows, float(stream["container-fps"]))
            for key in ("hwdec-current", "drops", "decoder_drops"):
                result[key] = stream[key]
            summary.append(result)
            out.writerows([name, *[r[k] for k in keys]] for r in rows)
            print(name, result["middle"], result["middle_dropped"], result["modes"])
    with (BASE / "summary.csv").open("w", newline="", encoding="utf8") as f:
        writer = csv.DictWriter(f, fieldnames=summary[0].keys())
        writer.writeheader()
        writer.writerows(summary)


if __name__ == "__main__":
    main()
