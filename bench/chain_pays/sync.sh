#!/bin/bash
# usage: bench/chain_pays/sync.sh   (from ppopt_rs/ of the chain-pays branch): sources, problems and scripts to ~/rpopt/chain-pays on Negishi
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/chain-pays/src ~/rpopt/chain-pays/probs ~/rpopt/chain-pays/logs ~/rpopt/chain-pays/out ~/rpopt/chain-pays/bin ~/rpopt/chain-pays/scripts'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX ./ $R:rpopt/chain-pays/src/
while read -r p d; do rsync -a bench/$d/$p.json $R:rpopt/chain-pays/probs/; done < bench/chain_pays/manifest.txt
rsync -a bench/chain_pays/ $R:rpopt/chain-pays/scripts/
ssh $R 'ls -d ~/rpopt/chain-pays/src/.cargo; ls ~/rpopt/chain-pays/probs | wc -l'
