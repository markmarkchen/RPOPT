#!/bin/bash
# usage: bench/chain_simd/sync.sh   (from ppopt_rs/ of the chain-simd branch): working tree to ~/rpopt/chain-simd/src-br;
# main (8a583f20, extracted beforehand into /tmp/csimd-main with `git archive 8a583f20 .`) to src-main; scripts to scripts/
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/chain-simd/{src-br,src-main,logs,out,bin,scripts}'
EX="--exclude=target --exclude=bench/results* --exclude=bench/problems* --exclude=python --exclude=verification"
rsync -a --delete $EX /tmp/csimd-main/ $R:rpopt/chain-simd/src-main/
rsync -a --delete $EX ./ $R:rpopt/chain-simd/src-br/
rsync -a bench/chain_simd/ $R:rpopt/chain-simd/scripts/
ssh $R 'ls -d ~/rpopt/chain-simd/src-*/.cargo'
