#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/profdoc/logs/%x_%j.out -e /home/hsuhsing/rpopt/profdoc/logs/%x_%j.err
# Builds, from ~/rpopt/profdoc/src/ppopt_rs (rsync of branch profile-doc), into ~/rpopt/profdoc/bin (plain release, no debug info; the code is the same as the timing build):
#   alg_time       calibration of the repetitions
#   hw_profile     hardware counters per solve
#   alloc_profile  feature alloc_count: counting allocator
#   solve_cg       solves under callgrind
# Node-local persistent target directory, one CPU per compile job, singleton so no two builds share it.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-profdoc-build
H=~/rpopt/profdoc
mkdir -p $H/bin
cd $H/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --release --example alg_time --example hw_profile --example solve_cg 2>&1 | tail -2
for b in alg_time hw_profile solve_cg; do cp $CARGO_TARGET_DIR/release/examples/$b $H/bin/$b; done
timeout 20m cargo build --release --features alloc_count --example alloc_profile 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/alloc_profile $H/bin/alloc_profile
md5sum $H/bin/*
git -C $H/src rev-parse HEAD 2>/dev/null || true
