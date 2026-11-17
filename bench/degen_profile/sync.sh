#!/bin/bash
# usage: bench/degen_profile/sync.sh   (from ppopt_rs/): copies sources and the eight problem files to ~/rpopt/degprof on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/degprof/src/ppopt_rs ~/rpopt/degprof/probs ~/rpopt/degprof/logs'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/degprof/src/ppopt_rs/
for p in pop_005 pop_009 pop_010 pop_012 pop_014 pop_021 pop_059 pop_081; do
  f=$(ls bench/problems*/$p.json | head -1)
  rsync -a $f $R:rpopt/degprof/probs/
done
ssh $R 'ls ~/rpopt/degprof/probs'
