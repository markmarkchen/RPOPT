#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/ss/logs/%x_%j.out -e /home/hsuhsing/rpopt/ss/logs/%x_%j.err
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-ss-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/ss/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
mkdir -p ~/rpopt/ss/bin
timeout 20m cargo build --profile profiling --example flame_solve 2>&1 | tail -2
cp $T/profiling/examples/flame_solve ~/rpopt/ss/bin/
timeout 20m cargo build --profile gate --features radius_split --example gap_ledger 2>&1 | tail -2
cp $T/gate/examples/gap_ledger ~/rpopt/ss/bin/
timeout 20m cargo build --profile gate --features lp_census --example lp_census 2>&1 | tail -2
cp $T/gate/examples/lp_census ~/rpopt/ss/bin/
md5sum ~/rpopt/ss/bin/*
