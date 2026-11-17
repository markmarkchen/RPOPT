#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/pd/logs/%x_%j.out -e /home/hsuhsing/rpopt/pd/logs/%x_%j.err
# release examples of ~/rpopt/pd/src into ~/rpopt/pd/bin/<example>_pd (node-local target, 1 CPU per compile job)
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-pd-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/pd/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
B=~/rpopt/pd/bin; mkdir -p $B
EX="region_hash dep_rows dep_locate alg_time walk_scale"
A=""; for e in $EX; do A="$A --example $e"; done
timeout 20m cargo build --release $A 2>&1 | tail -2
for e in $EX; do cp $CARGO_TARGET_DIR/release/examples/$e $B/${e}_pd; done
md5sum $B/*_pd
