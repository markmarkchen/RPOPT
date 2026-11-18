#!/bin/bash
# usage: bench/clip_fast/sync.sh <main|br>   (from ppopt_rs/ of the clip-fast branch)
# main: `git archive 8a583f20 .` (baseline) to ~/rpopt/clip-fast/src-main; br: the working tree to src-br; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/clip-fast/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
if [ "$1" = main ]; then
  T=$(mktemp -d); git archive 8a583f20 . | tar -x -C $T
  rsync -a --delete $EX $T/ $R:rpopt/clip-fast/src-main/; rm -rf $T
else
  rsync -a --delete $EX ./ $R:rpopt/clip-fast/src-br/
fi
rsync -a bench/clip_fast/ $R:rpopt/clip-fast/scripts/
