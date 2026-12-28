"""Generate deterministic test signals and validate the resulting streams with FFprobe."""
import argparse
import json
import subprocess
from pathlib import Path
from fractions import Fraction

OUT = Path(__file__).resolve().parents[1] / "target" / "media"
# label, dimensions, rate, encoder, sampling, transfer, seconds
CASES = [
    ("avc", "1920x1080", "24000/1001", "libx264", "yuv420p", "bt709", 10),
    ("main10", "1920x1080", "24", "libx265", "yuv420p10le", "bt709", 4),
    ("hevc4k", "3840x2160", "25", "libx265", "yuv420p", "bt709", 4),
    ("hdr10", "3840x2160", "30", "libx265", "yuv420p10le", "smpte2084", 4),
    ("hlg", "1920x1080", "50", "libx265", "yuv420p10le", "arib-std-b67", 4),
    ("av1", "3840x2160", "24", "libsvtav1", "yuv420p", "bt709", 4),
    ("vp9", "1280x720", "60", "libvpx-vp9", "yuv420p", "bt709", 4),
    ("full", "960x720", "30", "libx264", "yuv420p", "bt709", 4),
    ("limited", "960x720", "30", "libx264", "yuv420p", "bt709", 4),
    ("software", "640x360", "25", "ffv1", "yuv420p", "bt709", 4),
]
CODECS = dict(libx264="h264", libx265="hevc", libsvtav1="av1", **{"libvpx-vp9":"vp9", "ffv1":"ffv1"})

def generate(case, verify_only, *, crf=None, vfr=False):
    name, size, fps, encoder, fmt, trc, seconds = case
    path = OUT / (name + ".mkv")
    hdr = trc != "bt709"
    matrix = "bt2020nc" if hdr else "bt709"
    prim = "bt2020" if hdr else "bt709"
    levels = "pc" if name == "full" else "tv"
    src = f"testsrc2=size={size}:rate={fps},format={fmt}"
    if name in ("full", "limited"):
        base, span = (0,255) if levels == "pc" else (16,219)
        # Top half near-black steps, bottom half neutral ramp including endpoints.
        src = (f"nullsrc=size={size}:rate={fps},format=yuv420p,"
               f"geq=lum='if(lt(Y,H/2),{base}+floor(X*16/W),{base}+round({span}*X/(W-1)))':cb=128:cr=128")
    src += f",setparams=range={levels}:color_primaries={prim}:color_trc={trc}:colorspace={matrix}"
    cmd = ["ffmpeg","-nostdin","-hide_banner","-v","error","-y","-f","lavfi","-i",src,
           "-f","lavfi","-i","anullsrc=r=48000:cl=stereo"]
    if name == "avc":
        sub = OUT / "sample.srt"
        if not verify_only:
            sub.write_text("1\n00:00:00,500 --> 00:00:02,000\nMinFrame subtitle check\n", encoding="utf8")
        cmd += ["-i",str(sub),"-map","0:v","-map","1:a","-map","1:a","-map","2:s","-c:s","srt",
                "-metadata:s:a:0","language=eng","-metadata:s:a:1","language=fra"]
    cmd += ["-t",str(seconds),"-c:a","aac","-c:v",encoder,"-pix_fmt",fmt,
            "-color_range",levels,"-color_primaries",prim,"-color_trc",trc,"-colorspace",matrix]
    if vfr:
        # Alternate one-second sections at 60 and 30 fps, keeping original PTS.
        cmd += ["-vf", "select='if(mod(floor(t),2),not(mod(n,2)),1)'", "-fps_mode", "vfr"]
    if encoder == "libx265":
        params = "pools=4:frame-threads=2:log-level=error"
        if trc == "smpte2084":
            params += ":hdr10=1:master-display=G(13250,34500)B(7500,3000)R(34000,16000)WP(15635,16450)L(10000000,1):max-cll=1000,400"
        cmd += ["-preset","ultrafast","-crf",str(crf if crf is not None else 28),"-x265-params",params]
    elif encoder == "libx264":
        cmd += ["-preset","veryfast","-crf","0" if name in ("full","limited") else "22"]
    elif encoder == "libsvtav1":
        cmd += ["-preset","12","-crf",str(crf if crf is not None else 38),"-svtav1-params","lp=4"]
    elif encoder == "libvpx-vp9":
        cmd += ["-deadline","realtime","-cpu-used","8","-row-mt","1","-b:v","2M"]
    if not verify_only:
        subprocess.run(cmd+[str(path)],check=True)
    def probe(*args):
        return json.loads(subprocess.check_output(["ffprobe","-v","error","-of","json",*args,str(path)]))
    data = probe("-show_streams","-show_format")
    streams = data["streams"]
    video = next(s for s in streams if s["codec_type"]=="video")
    expected = {"codec_name":CODECS[encoder],"color_range":levels,"color_primaries":prim,
                "color_transfer":trc,"color_space":matrix,"width":int(size.split("x")[0]),
                "height":int(size.split("x")[1])}
    failures = [k for k,v in expected.items() if video.get(k)!=v]
    if vfr:
        pts = [round(float(f["pts_time"])*1000) for f in probe("-select_streams","v:0","-show_frames")["frames"]]
        gaps = {b-a for a,b in zip(pts,pts[1:])}
        if len(pts)!=45*seconds or not (gaps & {16,17} and gaps & {33,34} and gaps <= {16,17,33,34}):
            failures.append("variable timestamps")
    elif Fraction(video["avg_frame_rate"])!=Fraction(fps):
        failures.append("frame rate")
    if video["pix_fmt"].replace("yuvj","yuv")!=fmt:
        failures.append("rate/format")
    if sum(s["codec_type"]=="audio" for s in streams)!=(2 if name=="avc" else 1) or sum(s["codec_type"]=="subtitle" for s in streams)!=int(name=="avc"):
        failures.append("tracks")
    if abs(float(data["format"]["duration"])-seconds)>.15:
        failures.append("duration")
    if trc=="smpte2084":
        frames = probe("-select_streams","v:0","-read_intervals","%+#8","-show_frames")["frames"]
        side = {s["side_data_type"]:s for f in frames for s in f.get("side_data_list",[])}
        if int(side.get("Content light level metadata",{}).get("max_content",0))!=1000 or "Mastering display metadata" not in side:
            failures.append("HDR metadata")
        data["hdr_side_data"]=side
    if failures:
        raise ValueError((name, failures, video))
    (OUT / (name+".json")).write_text(json.dumps(data,indent=2),encoding="utf8")
    print(name,video["codec_name"],video.get("profile"),video["pix_fmt"],fps,levels,trc,path.stat().st_size,flush=True)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--verify-only",action="store_true")
    parser.add_argument("cases",nargs="*")
    args=parser.parse_args()
    if set(args.cases)-{c[0] for c in CASES}:
        parser.error("unknown case")
    OUT.mkdir(parents=True,exist_ok=True)
    for case in CASES:
        if not args.cases or case[0] in args.cases:
            generate(case,args.verify_only)
