"""Summarize process samples. Blank values mean unavailable counters."""
import csv
from pathlib import Path
from statistics import mean

base = Path(__file__).resolve().parents[1]/"target"/"bench"
with (base/"samples.csv").open(encoding="utf-8-sig") as source:
    rows=list(csv.DictReader(source))
fields=["cpu_pct","private_mib","working_mib","videodecode","codec","render","copy"]
with (base/"summary.csv").open("w",newline="",encoding="utf8") as output:
    writer=csv.DictWriter(output,fieldnames=["player","phase","run","samples",*fields])
    writer.writeheader()
    for player,phase in [("minframe","play"),("minframe","idle"),("mpv","play")]:
        data=[r for r in rows if r["player"]==player and r["phase"]==phase]
        if not data: continue
        for trial in sorted({r["run"] for r in data})+["pooled"]:
            selected=[r for r in data if trial=="pooled" or r["run"]==trial]
            result=dict(player=player,phase=phase,run=trial,samples=len(selected))
            for key in fields:
                values=[float(r[key]) for r in selected if r.get(key)]
                if values: result[key]=round(mean(values),4)
            writer.writerow(result)
            if trial=="pooled": print(result)
