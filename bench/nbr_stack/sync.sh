#!/bin/bash
# usage: bench/nbr_stack/sync.sh <main|br>   (from ppopt_rs/ of the nbr-stack branch)
# main: `git archive b9bb8f9d .` (baseline) to ~/rpopt/nbr-stack/src-main; br: the working tree to src-br; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/nbr-stack/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
if [ "$1" = main ]; then
  T=$(mktemp -d); git archive b9bb8f9d . | tar -x -C $T
  rsync -a --delete $EX $T/ $R:rpopt/nbr-stack/src-main/; rm -rf $T
else
  rsync -a --delete $EX ./ $R:rpopt/nbr-stack/src-br/
fi
rsync -a bench/nbr_stack/ $R:rpopt/nbr-stack/scripts/
