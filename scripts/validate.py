"""Run a real display matrix, or summarize a saved MinFrame diagnostic stream."""
import argparse
import csv
import re
import subprocess
from pathlib import Path
from media import CASES, OUT

ROOT=OUT.parents[1]
BIN=ROOT/"target/x86_64-pc-windows-msvc/release/minframe.exe"
BENCH=ROOT/"target/bench"
NUMBER=r"[-+.0-9eE]+"

def field(line,key):
    m=re.search(r"\b"+key+r"=Some\(("+NUMBER+r")\)",line)
    return float(m[1]) if m else None

def summarize(log):
    rows=[]
    row={}
    for line in log.read_text(encoding="utf8").splitlines():
        if line.startswith("event=restart "):
            row={"open_ms":int(re.search(r"open_ms=(\d+)",line)[1])}
            timings=[]
            sync=[]
        elif line.startswith("event=decode "):
            row["path"]=line.split("path=")[1].split()[0]
            row["bits"]=field(line,"surface_bits")
        elif line.startswith("event=property "):
            pair=re.search(r'key="(.*?)" value=Some\("(.*?)"\)',line)
            if pair: row[pair[1]]=pair[2]
        elif line.startswith("event=sample ") and row:
            av=field(line,"avsync")
            if av is not None: sync.append(abs(av)*1000)
        elif line.startswith("event=presentation ") and row:
            count=field(line,"count")
            if count is not None: timings.append((int(re.search(r"elapsed_ms=(\d+)",line)[1]),count))
        elif line.startswith("event=eof "):
            if not row: raise ValueError("EOF before playback restart")
            row["sync_samples"]=len(sync)
            row["max_abs_av_ms"]=round(max(sync),4) if sync else None
            if len(timings)>=2:
                elapsed=timings[-1][0]-timings[0][0]
                delta=timings[-1][1]-timings[0][1]
                if delta>0: row["mean_present_ms"]=round(elapsed/delta,3)
            for key in ("presents","drops","decoder_drops"):
                row[key]=field(line,key)
            rows.append(row)
            row={}
    return rows

def run(label,args,timeout):
    path=BENCH/(label+".log")
    with path.open("wb") as log:
        subprocess.run([BIN,*args],stderr=log,check=True,timeout=timeout)
    return path

def validate(path):
    rows=summarize(path)
    if [r.get("filename") for r in rows]!=[case[0]+".mkv" for case in CASES]:
        raise RuntimeError("Unexpected media sequence or missing EOF")
    for r in rows:
        if r.get("current-vo")!="gpu-next" or r.get("current-ao")!="wasapi" or (r["presents"] or 0)<2:
            raise RuntimeError(f"Check presentation and audio for {r['filename']}")
        print(r["filename"], r.get("hwdec-current"), r["drops"],r.get("mean_present_ms"),flush=True)
    columns=["filename","current-tracks/video/codec","container-fps","bits","path","hwdec-current",
             "video-params/primaries","video-params/gamma","video-params/colorlevels",
             "video-target-params/primaries","video-target-params/gamma","current-ao","open_ms",
             "presents","drops","decoder_drops","mean_present_ms","sync_samples","max_abs_av_ms"]
    with (BENCH/"matrix.csv").open("w",newline="",encoding="utf8") as f:
        writer=csv.DictWriter(f,fieldnames=columns,extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--log",type=Path,help="Summarize an existing matrix log without launching the player")
    parser.add_argument("--controls",action="store_true",help="Run timed transport and recovery checks instead of matrix")
    opts=parser.parse_args()
    BENCH.mkdir(parents=True,exist_ok=True)
    if opts.controls:
        for n in range(4):
            extra=["--recover-test"] if n==3 else []
            log=run("controls-"+str(n),["--smoke",*extra,OUT/"vp9.mkv"],25)
            text=log.read_text(encoding="utf8")
            if "event=eof " not in text or "confirmed=true" not in text or (extra and "event=restored " not in text):
                raise RuntimeError(log)
            print(next(line for line in text.splitlines() if line.startswith("event=seek_restart")),flush=True)
    else:
        validate(opts.log or run("matrix",["--diagnostics",*[OUT/(case[0]+".mkv") for case in CASES]],100))
