"""mk_losers.py: losers.csv (the 54 problems above 0.7 at goal status 8, with group A-D) and the manifest man_census.txt (losers + 3 controls).
Run from bench/redundancy_census/. A problem whose goal-status mplcp time exceeds LONG_MS gets 'noplain' (one counted solve only); otherwise the task also runs
one uncounted solve first as the plain reference."""
import csv
import glob
import os

LONG_MS = 60_000
CONTROLS = ["pop_046", "rand_t12_x5_m15_s0", "pop_056"]
rows = []
for l in open('../results/mplcp_goal_status_8.md'):
    c = [x.strip() for x in l.strip().strip('|').split('|')]
    if len(c) >= 12 and c[0] in ('A', 'B', 'C', 'D'):
        try:
            med = float(c[4])
        except ValueError:
            continue
        rows.append((c[0], c[2], int(c[1]), med, c[9]))
los = [r for r in rows if r[3] > 0.7]
base = {r['problem']: r for r in csv.DictReader(open('../goal_status_8/gs7_base.csv'))}
with open('losers.csv', 'w') as o:
    o.write('problem,group,params,gs8_ratio,winner,gs7_mplcp_ms\n')
    for g, p, n, m, w in los:
        o.write(f"{p},{g},{n},{m},{w},{base.get(p, {}).get('ms', 'nan')}\n")


def path(name):
    for d in ('problems', 'problems_large', 'problems_highdim', 'problems_lp', 'problems_lp_highdim'):
        if os.path.exists(f'../{d}/{name}.json'):
            return f'bench/{d}/{name}.json'
    raise SystemExit('no problem file ' + name)


with open('man_census.txt', 'w') as o:
    for g, p, n, m, w in los:
        ms = base.get(p, {}).get('ms', 'nan')
        try:
            long = float(ms) > LONG_MS
        except ValueError:
            long = False
        o.write(f"{p} {path(p)} {'noplain' if long else 'plain'} {g}\n")
    for p in CONTROLS:
        o.write(f"{p} {path(p)} plain X\n")
print(len(los), 'losers;', sum(1 for l in open('man_census.txt')), 'tasks')
