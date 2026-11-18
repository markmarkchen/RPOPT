#!/bin/bash
# usage: bench/rowlp_p1/sync.sh   (from ppopt_rs/ of the rowlp-p1 branch): branch sources to ~/rpopt/rowlp-p1/src-br,
# main (7e720e6e, extracted beforehand into /tmp/rl-main/ppopt_rs by `git archive 7e720e6e ppopt_rs | tar -x -C /tmp/rl-main`) to src-main on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/rowlp-p1/src-br ~/rpopt/rowlp-p1/src-main ~/rpopt/rowlp-p1/logs ~/rpopt/rowlp-p1/out ~/rpopt/rowlp-p1/bin ~/rpopt/rowlp-p1/scripts ~/rpopt/rowlp-p1/probs'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX ./ $R:rpopt/rowlp-p1/src-br/
rsync -a --delete $EX /tmp/rl-main/ppopt_rs/ $R:rpopt/rowlp-p1/src-main/
rsync -a bench/rowlp_p1/ $R:rpopt/rowlp-p1/scripts/
ssh $R 'ls -d ~/rpopt/rowlp-p1/src-br/.cargo ~/rpopt/rowlp-p1/src-main/.cargo'
