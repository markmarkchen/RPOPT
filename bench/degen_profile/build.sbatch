#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/degprof/logs/%x_%j.out -e /home/hsuhsing/rpopt/degprof/logs/%x_%j.err
# Builds, from ~/rpopt/degprof/src/ppopt_rs (rsync of branch degen-profile), into ~/rpopt/degprof/bin:
#   alg_time        plain release (default features), line tables in the binary for callgrind (debug info does not change code generation)
#   degen_profile   release + feature degen_profile
# Node-local persistent target directory, one CPU per compile job, singleton so no two builds share it.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-degprof-build
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
H=~/rpopt/degprof
mkdir -p $H/bin
cd $H/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --release --example alg_time 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/alg_time $H/bin/alg_time
timeout 20m cargo build --release --features degen_profile --example degen_profile 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/degen_profile $H/bin/degen_profile
md5sum $H/bin/*
git -C $H/src rev-parse HEAD 2>/dev/null || true
