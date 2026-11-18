#!/usr/bin/env python3
"""gate_cmp.py <out/gate>: sorted active sets (and the region_hash line) of the base run (main 2c238728) against the off (feature off) and on (counters on) runs."""
import glob
import os
import re
import sys

d = sys.argv[1]


def sh(f):
    m = re.search(r"region_hash\s+(\S+)", open(f).read())
    return m.group(1) if m else None


base = sorted(os.path.basename(f)[:-4] for f in glob.glob(d + '/hash_base/*.out'))
for lab in ('off', 'on'):
    same, hd, bad = 0, [], []
    for n in base:
        a = open(f'{d}/hash_base/{n}.sets').read()
        b = open(f'{d}/hash_{lab}/{n}.sets').read()
        if a == b:
            same += 1
            if sh(f'{d}/hash_base/{n}.out') != sh(f'{d}/hash_{lab}/{n}.out'):
                hd.append(n)
        else:
            bad.append(n)
    print(f'{lab}: {len(base)} programs, sets identical {same}, differ {bad}, identical sets but region_hash line differs {hd}')
