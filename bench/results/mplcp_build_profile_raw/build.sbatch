#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:40:00 -J bp_build --dependency=singleton -o /home/hsuhsing/rpopt/buildprof/logs/%x_%j.out -e /home/hsuhsing/rpopt/buildprof/logs/%x_%j.err
set -euo pipefail
export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/buildprof
cd ~/rpopt/buildprof/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
C=~/rpopt/bincache/src-b5dde0d26e90-lock-049f3bfd-ex-067dbd9c7c65/release; mkdir -p $C
cargo build --release --example build_profile --features radius_split 2>&1 | tail -3
cp $CARGO_TARGET_DIR/release/examples/build_profile $C/build_profile
md5sum $C/*
