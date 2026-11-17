#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/sf/logs/%x_%j.out -e /home/hsuhsing/rpopt/sf/logs/%x_%j.err
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-sf-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/sf/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
timeout 20m cargo build --profile profiling --example ss_warm 2>&1 | tail -2
cp $T/profiling/examples/ss_warm ~/rpopt/sf/bin/ss_warm_sf
md5sum ~/rpopt/sf/bin/*
