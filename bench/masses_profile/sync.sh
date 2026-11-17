#!/bin/bash
# usage: bench/masses_profile/sync.sh   (from ppopt_rs/): copies sources and the masses problem files to ~/rpopt/massprof on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/massprof/src/ppopt_rs ~/rpopt/massprof/probs ~/rpopt/massprof/logs ~/rpopt/massprof/bin'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/massprof/src/ppopt_rs/
for p in masses3_N2 masses4_N2 masses5_N2 masses6_N2 masses3_N4 masses4_N3 masses5_N3 masses4_N4; do
  f=$(ls bench/problems*/$p.json | head -1)
  rsync -a $f $R:rpopt/massprof/probs/
done
ssh $R 'ls ~/rpopt/massprof/probs'
