#!/bin/bash
# usage: bench/chain_colmajor/sync.sh   (from ppopt_rs/ of the chain-colmajor branch): working tree to ~/rpopt/chain-colmajor/src-br;
# main (8a583f20, extracted beforehand into /tmp/csimd-main with `git archive 8a583f20 .`) to src-main; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/chain-colmajor/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX /tmp/csimd-main/ $R:rpopt/chain-colmajor/src-main/
rsync -a --delete $EX ./ $R:rpopt/chain-colmajor/src-br/
rsync -a bench/chain_colmajor/ $R:rpopt/chain-colmajor/scripts/
ssh $R 'ls -d ~/rpopt/chain-colmajor/src-*/.cargo'
