#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/ss/logs/%x_%j.out -e /home/hsuhsing/rpopt/ss/logs/%x_%j.err
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-ss-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/ss/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
B=~/rpopt/ss/bin2; mkdir -p $B
timeout 20m cargo build --profile gate --example region_hash --example walk_scale 2>&1 | tail -1
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $B/
timeout 20m cargo build --profile profiling --example ss_warm 2>&1 | tail -1
cp $T/profiling/examples/ss_warm $B/
timeout 20m cargo build --release --example ss_cpi 2>&1 | tail -1
cp $T/release/examples/ss_cpi $B/
md5sum $B/*
