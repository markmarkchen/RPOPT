#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/pdcut/logs/%x_%j.out -e /home/hsuhsing/rpopt/pdcut/logs/%x_%j.err
# usage: sbatch build.sbatch <gate|release>. Trees ~/rpopt/pdcut/{B,C}/ppopt_rs: B = main 0dc28b94, C = this branch (dual-based certificate).
#   gate:    region_hash walk_scale dp_sets of B and C  -> bin/<example>_<tree>   (untimed gates)
#   release: presolve_cost alg_time of B and C           -> bin/<example>_<tree>   (timed)
# node-local persistent target (not removed at exit), one CPU per compile job.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-pdcut-build   # one persistent node-local build directory for all builds of this experiment (singleton: never two at once); a new node starts cold
B=~/rpopt/pdcut/bin; mkdir -p $B
for t in B C; do
  cd ~/rpopt/pdcut/$t/ppopt_rs
  find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
  if [ $1 = gate ]; then
    timeout 10m cargo build --profile gate --example region_hash --example walk_scale --example dp_sets 2>&1 | tail -2
    for e in region_hash walk_scale dp_sets; do cp $CARGO_TARGET_DIR/gate/examples/$e $B/${e}_$t; done
  else
    timeout 10m cargo build --release --example presolve_cost --example alg_time 2>&1 | tail -2
    for e in presolve_cost alg_time; do cp $CARGO_TARGET_DIR/release/examples/$e $B/${e}_$t; done
  fi
done
md5sum $B/*
