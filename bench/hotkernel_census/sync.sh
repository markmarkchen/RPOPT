#!/bin/bash
# usage: bench/hotkernel_census/sync.sh   (from ppopt_rs/ of the hotkernel-census branch): sources, the loser problem files and the scripts to ~/rpopt/hotkernel-census
set -euo pipefail
R=negishi.rcac.purdue.edu
H=rpopt/hotkernel-census
ssh $R "mkdir -p ~/$H/{src,probs,logs,bin,out,scripts}"
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ "${R}:$H/src/"
for p in $(cut -d, -f1 bench/hotkernel_census/set.csv | tail -n +2); do
  rsync -a $(ls bench/problems*/$p.json | head -1) "${R}:$H/probs/"
done
rsync -a bench/hotkernel_census/ "${R}:$H/scripts/"
ssh $R "ls ~/$H/probs | wc -l; ls ~/$H/src/.cargo"
