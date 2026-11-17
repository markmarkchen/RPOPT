#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/pd2/logs/%x_%j.out -e /home/hsuhsing/rpopt/pd2/logs/%x_%j.err
# release (timed) binaries: presolve_cost of O and N, alg_time of N; node-local target.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-pd2-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
B=~/rpopt/pd2/bin; mkdir -p $B
for t in O N; do
  cd ~/rpopt/pd2/$t/ppopt_rs
  find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
  EX="--example presolve_cost"
  [ $t = N ] && EX="$EX --example alg_time"
  timeout 9m cargo build --release $EX 2>&1 | tail -2
  cp $CARGO_TARGET_DIR/release/examples/presolve_cost $B/presolve_cost_$t
  [ $t = N ] && cp $CARGO_TARGET_DIR/release/examples/alg_time $B/alg_time_N
done
md5sum $B/*
