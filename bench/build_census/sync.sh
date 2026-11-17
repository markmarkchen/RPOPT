#!/bin/bash
# usage: bench/build_census/sync.sh   (from ppopt_rs/): copies the sources and the problem files to ~/rpopt/bcensus on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/bcensus/src/ppopt_rs ~/rpopt/bcensus/probs ~/rpopt/bcensus/logs ~/rpopt/bcensus/bin ~/rpopt/bcensus/out'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/bcensus/src/ppopt_rs/
while read p every; do
  f=$(ls bench/problems*/$p.json | head -1)
  rsync -a $f $R:rpopt/bcensus/probs/
done < bench/build_census/manifest.txt
