"""Lossless YUV code-value charts. No RGB conversion or reference image needed."""
import argparse
import hashlib
import json
import subprocess
from array import array
from media import OUT

WIDTH, HEIGHT = 1280, 720
# name, depth, full range, PQ, chroma subsampling factor
CHARTS = [
    ("black", 10, False, False, 1),
    ("steps8", 8, False, False, 1),
    ("steps10", 10, False, False, 1),
    ("full10", 10, True, False, 1),
    ("pqsteps", 10, False, True, 1),
    ("colour444", 10, False, False, 1),
    ("colour420", 10, False, False, 2),
]


def chart(name, depth, full, pq, sub):
    scale = 1 << (depth - 8)
    black, white = (0, (1 << depth) - 1) if full else (16 * scale, 235 * scale)
    neutral = 128 * scale
    colour = name.startswith("colour")
    fmt = ("yuv444p" if sub == 1 else "yuv420p") + ("10le" if depth == 10 else "")
    tags = dict(color_range="pc" if full else "tv", color_primaries="bt2020" if pq else "bt709",
                color_transfer="smpte2084" if pq else "bt709", color_space="bt2020nc" if pq else "bt709")

    def row(values):
        return bytes(values) if depth == 8 else array("H", values).tobytes()

    flat = lambda value, width: row([value] * width)
    if colour:
        # Constant mid-grey luma. Four chroma directions, then phase reversals
        # at 8, 4, 2 and 1 chroma samples. Amplitudes stay inside RGB gamut.
        y = flat(126 * scale, WIDTH) * HEIGHT
        w, h = WIDTH // sub, HEIGHT // sub

        def plane(axis):
            def sample(x):
                band, t = divmod(x, w // 4)
                sign = (1 if band < 2 else -1) if band % 2 == axis else 0
                return neutral + sign * round(48 * scale * t / (w // 4 - 1))
            buf = row(sample(x) for x in range(w)) * (h // 2)
            for stride in (8, 4, 2, 1):
                buf += row(neutral + (1 if (x // stride + axis) % 2 else -1) * 40 * scale
                           for x in range(w)) * (h // 8)
            return buf
        return fmt, tags, y + plane(0) + plane(1)
    if name == "black":
        y = flat(black, WIDTH) * HEIGHT
    else:
        # Four equal bands. Include below-black and above-white for limited range.
        bands = [
            [max(0, black-4) + x*20//WIDTH for x in range(WIDTH)],
            [black + round(32*scale*x/(WIDTH-1)) for x in range(WIDTH)],
            [black + round((white-black)*x/(WIDTH-1)) for x in range(WIDTH)],
            [min(white-15+x*20//WIDTH, (1 << depth)-1) for x in range(WIDTH)],
        ]
        y = b"".join(row(band) * (HEIGHT//4) for band in bands)
    return fmt, tags, y + flat(neutral, WIDTH) * HEIGHT * 2


def check(case, verify_only):
    name = case[0]
    fmt, tags, frame = chart(*case)
    path = OUT / (name + ".mkv")
    ff = ["ffmpeg", "-nostdin", "-v", "error"]
    if not verify_only:
        params = (f"setparams=range={tags['color_range']}:color_primaries={tags['color_primaries']}"
                  f":color_trc={tags['color_transfer']}:colorspace={tags['color_space']}")
        subprocess.run([*ff, "-y", "-f", "rawvideo", "-video_size", f"{WIDTH}x{HEIGHT}",
                        "-pixel_format", fmt, "-framerate", "1", "-i", "pipe:0",
                        "-vf", f"{params},loop=loop=11:size=1:start=0", "-frames:v", "12",
                        "-c:v", "ffv1", "-level", "3", "-slicecrc", "1",
                        "-color_range", tags["color_range"], "-colorspace", tags["color_space"],
                        "-color_primaries", tags["color_primaries"], "-color_trc", tags["color_transfer"],
                        path], input=frame, check=True)
    info = json.loads(subprocess.check_output(["ffprobe", "-v", "error", "-show_streams",
                       "-show_format", "-of", "json", path]))
    video, = info["streams"]
    for key, expected in dict(tags, pix_fmt=fmt, codec_name="ffv1", width=WIDTH, height=HEIGHT).items():
        if video.get(key) != expected:
            raise ValueError((name, key, video.get(key), expected))
    if abs(float(info["format"]["duration"]) - 12) > .01:
        raise ValueError("Incorrect chart duration")
    decoded = subprocess.check_output([*ff, "-i", path, "-frames:v", "1", "-f", "rawvideo", "pipe:1"])
    if decoded != frame:
        raise ValueError(f"Decoded code values differ for {name}")
    print(name, fmt, *tags.values(), hashlib.sha256(frame).hexdigest())


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-only", action="store_true")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    for case in CHARTS:
        check(case, args.verify_only)
