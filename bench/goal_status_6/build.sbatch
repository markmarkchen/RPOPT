#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/gs6/logs/%x_%j.out -e /home/hsuhsing/rpopt/gs6/logs/%x_%j.err
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-gs6-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/gs6/A/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --release --example alg_time 2>&1 | tail -3
K=~/rpopt/bincache/src-c5f9da807da5-lock-049f3bfd-ex-24f887ee37cd
mkdir -p $K/release
cp $CARGO_TARGET_DIR/release/examples/alg_time $K/release/
echo "main b5aec56a (goal status 6); key = git tree hashes of ppopt_rs/src, Cargo.lock, examples" > $K/README
md5sum $K/release/alg_time
