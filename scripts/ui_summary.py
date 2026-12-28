"""Pool 2 matched AVC trials. Exclude incomplete or transition sample intervals."""
import argparse
import csv
import re
import statistics as stats
from pathlib import Path

parser=argparse.ArgumentParser()
parser.add_argument("--wide",action="store_true",help="Compare Wide Solid and Liquid to the same Phase 3 reference")
wide=parser.parse_args().wide
root=Path(__file__).resolve().parents[1]
source=root/"target/phase3"
out=root/"benchmarks/ui"
out.mkdir(exist_ok=True)
rows=[]
raw=[]
cases=["preui","hidden","solid","translucent","frosted","liquid","menu","motion","off","economy"]
if wide:
    cases=["preui","wide-solid","wide-liquid"]
surface=None
for case in cases:
    samples=[]
    starts=[]
    times=[]
    drops=[]
    idle=[]
    settled=[]
    costs=[]
    for run in [1,2]:
        name=f"preui{run}" if case=="preui" else f"ui-{case}-{run}"
        text=(source/(name+".log")).read_text(encoding="utf8")
        if wide and case != "preui":
            expected=case.split("-")[-1].title()
            actual=re.search(r"event=eof .*surface=(\(\d+, \d+\))",text)
            if not actual or text.count("event=restart ")!=1 or "event=action " in text or "stage=Paused " in text:
                raise RuntimeError(f"{name} was interrupted. Repeat steady playback without interacting.")
            if f"effective=Some({expected}) menu=None layout=Wide" not in text:
                raise RuntimeError(f"Unexpected layout or material in {name}")
            if surface and surface!=actual[1]:
                raise RuntimeError(f"Client size changed in {name}")
            surface=actual[1]
        starts.append(int(re.search(r"event=restart elapsed_ms=(\d+)",text)[1]))
        end=int(re.search(r"event=eof .*elapsed_ms=(\d+)",text)[1])
        drops.extend(map(int,re.search(r"event=eof .* drops=Some\((\d+)\) decoder_drops=Some\((\d+)\)",text).groups()))
        for key,values in [("idle",idle),("settled",settled)]:
            values.append(int(re.search(f"stage={key} ms=\\d+ ws=(\\d+)",text)[1])/1048576)
        if case in ("menu","motion"):
            latencies=[int(n) for n in re.findall(r"event=ui_commit message=256 latency_us=(\d+)",text)]
            assert len(latencies)==(1 if case=="menu" else 14)
            costs.extend(latencies[::2])
        prev=0
        cpu=seconds=0
        with (source/(name+".csv")).open() as f:
            for s in csv.DictReader(f):
                t=float(s["seconds"])
                if prev>=starts[-1]/1000+1 and t<=end/1000-1:
                    samples.append(s)
                    raw.append(dict(case=case,run=run,**s))
                    cpu+=float(s["cpu_pct"])*16*(t-prev)/100
                    seconds+=t-prev
                prev=t
        times.append(cpu/seconds*1000)
    row=dict(case=case,n=len(samples),restart_ms=round(stats.mean(starts),2),drops=sum(drops),
        cpu_ms_per_s=round(stats.mean(times),2),idle_mib=round(stats.mean(idle),2),
        settled_mib=round(stats.mean(settled),2),menu_commit_us=stats.median(costs) if costs else "")
    for col in ("cpu_pct","working_mib","private_mib","codec","render","copy","gpu_dedicated_mib","gpu_shared_mib","handles"):
        values=[float(r[col]) for r in samples if r[col]]
        row[col]=round(stats.mean(values),4) if values else ""
    rows.append(row)
    print(case, row["restart_ms"], row["cpu_pct"],row["working_mib"],row["render"],row["idle_mib"], row["drops"])
for path,data in [("summary",rows),("samples",raw)]:
    if wide: path="wide-"+path
    with (out/(path+".csv")).open("w",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=data[0])
        writer.writeheader()
        writer.writerows(data)
