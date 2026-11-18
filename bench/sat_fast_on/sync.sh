#!/bin/bash
# usage: bench/sat_fast_on/sync.sh <main|br>   (from ppopt_rs/ of the sat-fast-on branch)
# main: `git archive 099a51eb .` (baseline) to ~/rpopt/sat-fast-on/src-main; br: the working tree to src-br; bench/problems* next to each; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/sat-fast-on/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
if [ "$1" = main ]; then
  T=$(mktemp -d); git archive 099a51eb . | tar -x -C $T
  rsync -a --delete $EX $T/ $R:rpopt/sat-fast-on/src-main/
  rsync -a $T/bench/problems* $R:rpopt/sat-fast-on/src-main/bench/; rm -rf $T
else
  rsync -a --delete $EX ./ $R:rpopt/sat-fast-on/src-br/
  rsync -a bench/problems* $R:rpopt/sat-fast-on/src-br/bench/
fi
rsync -a bench/sat_fast_on/ $R:rpopt/sat-fast-on/scripts/
