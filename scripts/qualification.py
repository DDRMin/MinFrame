"""Build compact evidence tables from local soak and timing logs."""
import csv
import hashlib
import re
import sys
from statistics import mean
from validate import ROOT, OUT, summarize

BASE = ROOT / "target/phase3"
FIELDS = [
    "filename", "container-fps", "bits", "hwdec-current", "current-ao",
    "video-params/colormatrix", "video-params/colorlevels", "video-params/primaries",
    "video-params/gamma", "video-params/max-luma", "video-params/max-cll", "video-params/max-fall",
    "video-target-params/primaries", "video-target-params/gamma", "video-target-params/colorlevels",
    "video-target-params/max-luma", "video-target-params/min-luma", "tone-mapping", "dither-depth",
    "display-fps", "estimated-display-fps", "presents", "drops", "decoder_drops", "max_abs_av_ms",
]


def table(name, rows):
    with (BASE / (name + ".csv")).open("w", encoding="utf8", newline="") as f:
        out = csv.DictWriter(f, fieldnames=rows[0].keys())
        out.writeheader()
        out.writerows(rows)


def process(label):
    log = BASE / (label + ".log")
    stages = []
    for line in log.read_text(encoding="utf8").splitlines():
        if line.startswith("event=memory "):
            record = dict(field.split("=") for field in line.split()[1:])
            stages.append(record)
    if not stages or stages[-1]["stage"] != "settled":
        raise RuntimeError(f"Missing lifecycle data for {label}")
    table(label + "-memory", stages)
    playback = summarize(log)
    if len(playback) != sum(s["stage"] == "eof" for s in stages) or not playback:
        raise RuntimeError("Missing EOF")
    restarts = [float(s["ms"]) / 1000 for s in stages if s["stage"] == "restart"]
    ends = [float(s["ms"]) / 1000 for s in stages if s["stage"] == "eof"]
    with (BASE / (label + ".csv")).open(encoding="utf-8-sig") as f:
        samples = list(csv.DictReader(f))
    result = []
    for start, end, clip in zip(restarts, ends, playback, strict=True):
        # Omit the sample spanning startup and the first/last second.
        subset = [v for u, v in zip(samples, samples[1:])
                  if float(u["seconds"]) >= start+1 and float(v["seconds"]) <= end-1]
        row = dict(label=label, start_s=start, end_s=end, samples=len(subset))
        for key in samples[0]:
            if key == "seconds":
                continue
            values = [float(s[key]) for s in subset if s[key]]
            row[key] = round(mean(values), 4) if values else None
        result.append(row)
    return result, playback


def main(labels):
    perf, media = [], []
    for label in labels:
        summary, playback = process(label)
        for item, clip in zip(summary, playback, strict=True):
            perf.append(dict(filename=clip["filename"], **item))
            media.append((label, clip))
    for path in sorted((BASE / "timing").glob("*.log")):
        clip, = summarize(path)
        media.append(("timing", clip))
    hashes = {}
    rows = []
    for label, clip in media:
        name = clip["filename"]
        if name not in hashes:
            with (OUT / name).open("rb") as source:
                hashes[name] = hashlib.file_digest(source, "sha256").hexdigest()
        rows.append(dict(run=label, sha256=hashes[name], **{k: clip.get(k) for k in FIELDS}))
    table("playback", rows)
    table("performance", perf)


if __name__ == "__main__":
    main(sys.argv[1:] or ["lifecycle", "sustained", "stress"])
