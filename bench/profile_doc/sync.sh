#!/bin/bash
# usage: bench/profile_doc/sync.sh   (from ppopt_rs/): copies sources, the thirteen problem files and the manifests to ~/rpopt/profdoc on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/profdoc/src/ppopt_rs ~/rpopt/profdoc/probs ~/rpopt/profdoc/logs ~/rpopt/profdoc/bin ~/rpopt/profdoc/man'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/profdoc/src/ppopt_rs/
for p in pop_097 rand_t8_x5_m20_s1 pop_009 pop_010 pop_014 pop_021 pop_059 pop_081 masses3_N2 masses4_N2 masses5_N2 masses6_N2 masses4_N3 masses5_N3 masses4_N4; do
  f=$(ls bench/problems*/$p.json | head -1)
  rsync -a $f $R:rpopt/profdoc/probs/
done
rsync -a bench/profile_doc/man_*.txt $R:rpopt/profdoc/man/
ssh $R 'ls ~/rpopt/profdoc/probs'
