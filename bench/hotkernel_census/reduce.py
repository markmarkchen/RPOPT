#!/usr/bin/env python3
"""reduce.py <callgrind out .gz (--dump-instr=yes --compress-pos=no --compress-strings=no --collect-jumps=yes --branch-sim=yes)> <binary> <nsolves> <out .json.gz>

Per-instruction attribution with inline folding:
  1. parse the cost lines (instruction address, Ir, Bc, Bcm), the call counts per callee and the conditional-jump counts;
  2. map every instruction address with `addr2line -a -i -f -C -e <binary>` to its inline chain (innermost frame first);
  3. charge the instruction to the innermost frame whose file is under ppopt_rs/src (so inlined std iterator code counts against the source
     loop that called it); instructions with no such frame are charged to their physical function as '[lib] <function>'.
Writes, per solve: totals, per key (file, line, function) Ir / library-inline Ir / Bc / Bcm / hottest-instruction executions / loop latch stats,
and per physical function self Ir and call counts."""
import gzip, json, re, subprocess, sys
from collections import defaultdict

cgf, binary, nsol, outf = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
RP = re.compile(r"rpbuild/src/((?:src|examples)/.*)$")

# ---------------------------------------------------------------- parse
ir = defaultdict(int); bc = defaultdict(int); bcm = defaultdict(int)
fnof = {}
calls = defaultdict(int)       # callee -> call count
jc = defaultdict(lambda: [0, 0, 0])   # source addr -> [executed, taken, target]
fn = None; cfn = None; skip = False; pend_j = None
for raw in gzip.open(cgf, "rt"):
    c = raw[0] if raw else ""
    if c in "0123456789":
        p = raw.split()
        if len(p) < 3:
            continue      # position line that closes a jump record (no costs)
        if skip:
            skip = False; continue
        a = int(p[0], 16)
        ir[a] += int(p[2])
        if len(p) > 4:
            bc[a] += int(p[3]); bcm[a] += int(p[4])
        fnof[a] = fn
        if pend_j is not None:
            # a jump line belongs to the cost line that follows it? (decided by the pilot check, see jump_src below)
            pend_j = None
        continue
    if raw.startswith("fn="):
        fn = raw[3:].strip()
    elif raw.startswith("cfn="):
        cfn = raw[4:].strip()
    elif raw.startswith("calls="):
        calls[cfn] += int(raw.split()[0][6:]); skip = True
    elif raw.startswith(("jcnd=", "jump=")):
        pass  # handled by jump pass below

# jumps: second pass, with the source address = the previous cost line's address (callgrind writes the jump line after the cost line of its source)
last_a = None; fn = None; skip = False
for raw in gzip.open(cgf, "rt"):
    c = raw[0] if raw else ""
    if c in "0123456789":
        if len(raw.split()) < 3:
            continue
        if skip:
            skip = False; continue
        last_a = int(raw.split()[0], 16)
    elif raw.startswith("calls="):
        skip = True
    elif raw.startswith("jcnd="):
        e, t = raw[5:].split()[0].split("/")
        tgt = int(raw.split()[1], 16)
        j = jc[last_a]; j[0] += int(e); j[1] += int(t); j[2] = tgt

# ---------------------------------------------------------------- load offset (PIE): entry of solve_cg::run_solve
nm = subprocess.run(["nm", "-C", binary], capture_output=True, text=True).stdout
sym = {}
for l in nm.splitlines():
    p = l.split(" ", 2)
    if len(p) == 3 and p[0] and p[1] in "tTwW":
        sym.setdefault(p[2].strip(), int(p[0], 16))
tgt = "solve_cg::run_solve"
cand = [a for a, f in fnof.items() if f and f.startswith(tgt)]
off = (min(cand) - sym[tgt]) if (cand and tgt in sym) else 0
if off % 0x1000 and abs(off) > 0x10000000:   # nonsense: fall back to 0
    off = 0
print("load offset 0x%x" % off, file=sys.stderr)

# ---------------------------------------------------------------- symbolize
addrs = sorted(ir)
inp = "\n".join("0x%x" % (a - off) for a in addrs) + "\n"
r = subprocess.run(["addr2line", "-a", "-i", "-f", "-C", "-e", binary], input=inp, capture_output=True, text=True)
chains = {}
cur = None; fnm = None
for l in r.stdout.splitlines():
    if l.startswith("0x") and ":" not in l:
        cur = int(l, 16) + off; chains[cur] = []; fnm = None
    elif fnm is None:
        fnm = l
    else:
        f, _, ln = l.rpartition(":")
        ln = ln.split()[0]
        chains[cur].append((fnm, f, int(ln) if ln.isdigit() else 0)); fnm = None

# ---------------------------------------------------------------- aggregate
K = {}
def key_rec(k):
    if k not in K:
        K[k] = dict(ir=0, lib=0, bc=0, bcm=0, maxexec=0, n=0, latch=[], libf=defaultdict(int), sym=defaultdict(int), addrs=[])
    return K[k]
for a in addrs:
    ch = chains.get(a, [])
    hit = None; caller = ""
    for i, (f, fl, ln) in enumerate(ch):
        m = RP.search(fl)
        if m:
            if hit is None:
                hit = (m.group(1), ln, f, i)
            else:
                caller = "%s:%d" % (m.group(1), ln); break   # next rpopt frame outward: the source line that inlined / called the hit
    if hit:
        k = (hit[0], hit[1], hit[2], caller); inl = hit[3] > 0
    else:
        k = ("[lib]", 0, fnof.get(a) or "?", ""); inl = False
    d = key_rec(k)
    d["ir"] += ir[a]; d["bc"] += bc[a]; d["bcm"] += bcm[a]
    d["n"] += 1; d["maxexec"] = max(d["maxexec"], ir[a])
    if inl:
        d["lib"] += ir[a]
        d["libf"][ch[0][1].split("/")[-1]] += ir[a]
    d["sym"][fnof.get(a) or "?"] += ir[a]
    d["addrs"].append(a)
    j = jc.get(a)
    if j and j[0] > 0 and j[2] - off < a - off and j[1] > 0.5 * j[0]:   # backward taken: loop latch
        d["latch"].append((j[0], j[1]))
fnself = defaultdict(int)
for a, f in fnof.items():
    fnself[f] += ir[a]
tot = sum(ir.values())
out = dict(nsolves=nsol, total_ir=tot / nsol, bc=sum(bc.values()) / nsol, bcm=sum(bcm.values()) / nsol, offset=off,
           unmapped=sum(ir[a] for a in addrs if not chains.get(a)) / nsol,
           keys=[dict(file=k[0], line=k[1], func=k[2], caller=k[3], ir=v["ir"] / nsol, lib=v["lib"] / nsol, bc=v["bc"] / nsol, bcm=v["bcm"] / nsol,
                      maxexec=v["maxexec"] / nsol, n=v["n"],
                      latch=[(e / nsol, t / nsol) for e, t in sorted(v["latch"], reverse=True)[:3]],
                      libf=dict(sorted(((f, x / nsol) for f, x in v["libf"].items()), key=lambda z: -z[1])[:4]),
                      sym=dict(sorted(((f, x / nsol) for f, x in v["sym"].items()), key=lambda z: -z[1])[:3]))
                 for k, v in K.items() if v["ir"] / tot > 1e-5],
           fnself={f: x / nsol for f, x in fnself.items() if x / tot > 1e-5},
           calls={f: x / nsol for f, x in calls.items() if x / nsol >= 1})
json.dump(out, gzip.open(outf, "wt"))
print("total Ir/solve %.1f M, mapped keys %d, unmapped %.1f%%" % (tot / nsol / 1e6, len(K), 100 * out["unmapped"] * nsol / tot), file=sys.stderr)
