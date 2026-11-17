#!/bin/bash
# usage: bench/build_census/check_sync.sh   (from ppopt_rs/): copies the sources, the 4 problem files and their census json to ~/rpopt/build-census-2 on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/build-census-2/src/ppopt_rs ~/rpopt/build-census-2/probs ~/rpopt/build-census-2/census ~/rpopt/build-census-2/logs ~/rpopt/build-census-2/bin ~/rpopt/build-census-2/out'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/build-census-2/src/ppopt_rs/
for p in $(cat bench/build_census/check_manifest.txt); do
  rsync -a $(ls bench/problems*/$p.json | head -1) $R:rpopt/build-census-2/probs/
  rsync -a bench/results/mplcp_build_census_raw/$p/$p.json $R:rpopt/build-census-2/census/
done
rsync -a bench/build_census/check_manifest.txt $R:rpopt/build-census-2/
