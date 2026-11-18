#!/bin/bash
# usage: bench/chain_skip/sync.sh   (from ppopt_rs/ of the chain-skip branch): branch sources to ~/rpopt/chain-skip/src-br,
# main (507f59cc, extracted beforehand into /tmp/cs-main from `git archive 507f59cc .`) to src-main on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/chain-skip/src-br ~/rpopt/chain-skip/src-main ~/rpopt/chain-skip/logs ~/rpopt/chain-skip/out ~/rpopt/chain-skip/bin ~/rpopt/chain-skip/scripts ~/rpopt/chain-skip/probs'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX ./ $R:rpopt/chain-skip/src-br/
rsync -a --delete $EX /tmp/cs-main/ $R:rpopt/chain-skip/src-main/
rsync -a bench/chain_skip/ $R:rpopt/chain-skip/scripts/
ssh $R 'ls -d ~/rpopt/chain-skip/src-br/.cargo ~/rpopt/chain-skip/src-main/.cargo'
