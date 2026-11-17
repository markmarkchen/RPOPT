#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/profdoc/logs/%x_%j.out -e /home/hsuhsing/rpopt/profdoc/logs/%x_%j.err
# Rebuilds only hw_profile (the counter helper changed: one fd per event, pinned). Same persistent target directory and flags as build.sbatch.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-profdoc-build
H=~/rpopt/profdoc
cd $H/src/ppopt_rs
timeout 20m cargo build --release --example hw_profile 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/hw_profile $H/bin/hw_profile.new
mv $H/bin/hw_profile.new $H/bin/hw_profile
md5sum $H/bin/hw_profile
