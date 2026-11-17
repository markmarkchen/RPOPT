#!/bin/bash
# usage: bench/thin_diag/sync.sh   (from ppopt_rs/): copies sources (with .cargo/) and the problem files to ~/rpopt/thin-diag on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/thin-diag/src/ppopt_rs ~/rpopt/thin-diag/probs ~/rpopt/thin-diag/logs ~/rpopt/thin-diag/bin'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/thin-diag/src/ppopt_rs/
for p in masses4_N3 masses5_N3 masses4_N4; do
  rsync -a bench/problems_large/$p.json $R:rpopt/thin-diag/probs/
done
ssh $R 'ls ~/rpopt/thin-diag/probs; ls -la ~/rpopt/thin-diag/src/ppopt_rs/.cargo'
