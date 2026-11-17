#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/massprof/logs/%x_%j.out -e /home/hsuhsing/rpopt/massprof/logs/%x_%j.err
# Builds, from ~/rpopt/massprof/src/ppopt_rs (rsync of branch masses-profile), into ~/rpopt/massprof/bin:
#   alg_time        plain release (default features), line tables in the binary for callgrind (debug info does not change code generation)
#   degen_profile   release + feature degen_profile
# Node-local persistent target directory, one CPU per compile job, singleton so no two builds share it.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-degprof-build
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
H=~/rpopt/massprof
mkdir -p $H/bin
cd $H/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m true

timeout 20m cargo build --release --features degen_profile --example degen_profile 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/degen_profile $H/bin/degen_profile
md5sum $H/bin/*
