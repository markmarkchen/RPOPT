#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/pd2/logs/%x_%j.out -e /home/hsuhsing/rpopt/pd2/logs/%x_%j.err
# gate-profile (untimed) binaries of the three trees ~/rpopt/pd2/{M,O,N}/ppopt_rs into ~/rpopt/pd2/bin/<example>_<tree>; node-local target, one CPU per compile job.
#   M = main 4b73704c (no presolve), O = fa99d0b3 (presolve-default, the sequential removal), N = this branch (two-stage removal)
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-pd2-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
B=~/rpopt/pd2/bin; mkdir -p $B
for t in M O N; do
  cd ~/rpopt/pd2/$t/ppopt_rs
  find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
  EX="--example region_hash --example walk_scale"
  [ $t = N ] && EX="$EX --example dp_sets"
  timeout 8m cargo build --profile gate $EX 2>&1 | tail -2
  for e in region_hash walk_scale; do cp $CARGO_TARGET_DIR/gate/examples/$e $B/${e}_$t; done
  [ $t = N ] && cp $CARGO_TARGET_DIR/gate/examples/dp_sets $B/dp_sets_N
done
md5sum $B/*
