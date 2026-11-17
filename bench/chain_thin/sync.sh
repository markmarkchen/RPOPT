#!/bin/bash
# usage: bench/chain_thin/sync.sh   (from ppopt_rs/ of the chain-thin branch): branch sources to ~/rpopt/chain-thin/src-br, main (3e5d2cd4) to src-main on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/chain-thin/src-br ~/rpopt/chain-thin/src-main ~/rpopt/chain-thin/logs ~/rpopt/chain-thin/out ~/rpopt/chain-thin/bin ~/rpopt/chain-thin/scripts'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX ./ $R:rpopt/chain-thin/src-br/
rm -rf /tmp/ct-main
mkdir -p /tmp/ct-main
git archive 3e5d2cd4 . | tar -x -C /tmp/ct-main
rsync -a --delete $EX /tmp/ct-main/ $R:rpopt/chain-thin/src-main/
rsync -a bench/chain_thin/ $R:rpopt/chain-thin/scripts/
ssh $R 'ls -d ~/rpopt/chain-thin/src-br/.cargo ~/rpopt/chain-thin/src-main/.cargo'
