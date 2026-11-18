#!/bin/bash
# usage: bench/losers_gs7/sync.sh   (from ppopt_rs/): copies sources, the five problem files and the scripts to ~/rpopt/loser-reprofile on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/loser-reprofile/src/ppopt_rs ~/rpopt/loser-reprofile/probs ~/rpopt/loser-reprofile/logs ~/rpopt/loser-reprofile/bin ~/rpopt/loser-reprofile/out'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/loser-reprofile/src/ppopt_rs/
for p in pop_009 pop_010 pop_014 pop_021 pop_059 $(cat bench/losers_gs7/names_all.txt); do
  rsync -a $(ls bench/problems*/$p.json | head -1) $R:rpopt/loser-reprofile/probs/
done
rsync -a bench/losers_gs7/*.sbatch bench/losers_gs7/man_*.txt $R:rpopt/loser-reprofile/
ssh $R 'ls ~/rpopt/loser-reprofile ~/rpopt/loser-reprofile/probs'
