#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/mr/logs/%x_%j.out -e /home/hsuhsing/rpopt/mr/logs/%x_%j.err
# release build (node-local target), 1 CPU per compile job. usage: sbatch build.sbatch <src dir under ~/rpopt/mr> <feature list or ""> <binary suffix>
#   builds example region_hash and copies it to ~/rpopt/mr/bin/region_hash_<suffix>
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-mr-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
src=$1; feat=$2; suf=$3
cd ~/rpopt/mr/$src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
B=~/rpopt/mr/bin; mkdir -p $B
if [ -n "$feat" ]; then F="--features $feat"; else F=""; fi
timeout 20m cargo build --release $F --example region_hash --example walk_scale 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/region_hash $B/region_hash_$suf; cp $CARGO_TARGET_DIR/release/examples/walk_scale $B/walk_scale_$suf
md5sum $B/*
