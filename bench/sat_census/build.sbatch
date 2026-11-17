#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/sat/logs/%x_%j.out -e /home/hsuhsing/rpopt/sat/logs/%x_%j.err
# release build with the sat_census counters (one build, node-local target), 1 CPU per compile job
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-sat-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/sat/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
B=~/rpopt/sat/bin; mkdir -p $B
timeout 20m cargo build --release --features sat_census --example region_hash --example walk_scale 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/region_hash $CARGO_TARGET_DIR/release/examples/walk_scale $B/
md5sum $B/*
