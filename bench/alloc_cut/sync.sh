#!/bin/bash
# usage: bench/alloc_cut/sync.sh <main|br>   (from ppopt_rs/ of the alloc-cut branch)
# main: `git archive 41533d22 .` (baseline) to ~/rpopt/alloc-cut/src-main; br: the working tree to src-br; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/alloc-cut/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
if [ "$1" = main ]; then
  T=$(mktemp -d); git archive 41533d22 . | tar -x -C $T
  rsync -a --delete $EX $T/ $R:rpopt/alloc-cut/src-main/; rm -rf $T
else
  rsync -a --delete $EX ./ $R:rpopt/alloc-cut/src-br/
fi
rsync -a bench/alloc_cut/ $R:rpopt/alloc-cut/scripts/
