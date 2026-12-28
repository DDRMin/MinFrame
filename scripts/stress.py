"""Small local 60 Hz stress sources. Remux to extend a clip without re-encoding."""
import argparse
import json
import shutil
import subprocess
from media import OUT, generate

CASES = [
    ("avc60", "1920x1080", "60", "libx264", "yuv420p", "bt709", 6),
    ("hevc60", "3840x2160", "60", "libx265", "yuv420p10le", "bt709", 6),
    ("av160", "3840x2160", "60", "libsvtav1", "yuv420p10le", "bt709", 6),
    ("pq60", "3840x2160", "60", "libx265", "yuv420p10le", "smpte2084", 6),
    ("widevfr", "1920x800", "60", "libx264", "yuv420p", "bt709", 6),
    ("portrait", "720x1280", "60", "libx264", "yuv420p", "bt709", 6),
]


def extend(name, seconds):
    source = OUT / (name + ".mkv")
    dest = OUT / (name + "-long.mkv")
    if shutil.disk_usage(OUT).free < source.stat().st_size * (seconds // 6 + 2) + 2**30:
        raise RuntimeError("Insufficient free space for remux")
    subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-y", "-stream_loop", "-1",
                    "-i", source, "-map", "0", "-t", str(seconds), "-c", "copy", dest], check=True)
    duration = float(subprocess.check_output(["ffprobe", "-v", "error", "-show_entries",
                     "format=duration", "-of", "csv=p=0", dest]))
    if abs(duration-seconds) > .15:
        raise ValueError(duration)
    print(dest.name, duration, "seconds")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-only", action="store_true")
    parser.add_argument("--extend", choices=[c[0] for c in CASES])
    parser.add_argument("--seconds", type=int, default=90)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    if args.extend:
        if not 12 <= args.seconds <= 86400:
            parser.error("Use 12 to 86400 seconds")
        extend(args.extend, args.seconds)
    else:
        for case in CASES:
            name = case[0]
            high = name in ("av160", "hevc60")
            generate(case, args.verify_only, crf=12 if high else None, vfr=name == "widevfr")
            data = json.loads((OUT / (name + ".json")).read_text(encoding="utf8"))
            mbps = int(data["format"]["bit_rate"]) / 1e6
            print(name, round(mbps, 2), "Mbps", flush=True)
            if high and mbps < 40:
                raise ValueError("Expected at least 40 Mbps")
