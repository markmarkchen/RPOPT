#!/usr/bin/env python3
# usage: merge.py <outdir> > census.json   (one record per (program, variant): the STAGE lines of its task file, plus completion flags)
import glob, json, os, sys

recs = {}
for f in sorted(glob.glob(os.path.join(sys.argv[1], "*.txt"))):
    key = os.path.basename(f)[:-4]
    r = {"key": key, "done": False, "exit": None}
    for l in open(f):
        if l.startswith("STAGE "):
            _, name, js = l.split(" ", 2)
            r[name] = json.loads(js)
        elif l.startswith("DONE"):
            r["done"] = True
        elif l.startswith("EXIT"):
            r["exit"] = l.split()[1]
        elif l.startswith("node "):
            r["node"] = l.strip()
    recs[key] = r
json.dump(recs, sys.stdout)
