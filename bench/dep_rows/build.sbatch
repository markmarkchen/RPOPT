#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/dd/logs/%x_%j.out -e /home/hsuhsing/rpopt/dd/logs/%x_%j.err
# release build (node-local target), 1 CPU per compile job. usage: sbatch build.sbatch <feature list or ""> <binary suffix> <example...>
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-dd-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
feat=$1; suf=$2; shift 2
cd ~/rpopt/dd/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
B=~/rpopt/dd/bin; mkdir -p $B
if [ -n "$feat" ]; then F="--features $feat"; else F=""; fi
EX=""; for e in "$@"; do EX="$EX --example $e"; done
timeout 20m cargo build --release $F $EX 2>&1 | tail -2
for e in "$@"; do cp $CARGO_TARGET_DIR/release/examples/$e $B/${e}_$suf; done
md5sum $B/*
