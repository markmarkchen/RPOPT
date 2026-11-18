"""mkgate.py <base manifest> <label>...: gate manifest (stdout) for each label (main, or a MPLCP_CHAIN_SKIP_T value).
The base manifest (gate_base.txt) holds the 163 gate programs and 50 walk-scale variants with label main; the 6 high-dimension problems point at box118/src-new."""
import sys
base = [l.split() for l in open(sys.argv[1]) if l.strip()]
for lab in sys.argv[2:]:
    for f in base:
        print(' '.join([f[0], lab] + f[2:]))
