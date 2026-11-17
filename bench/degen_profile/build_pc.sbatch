#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/degprof/logs/%x_%j.out -e /home/hsuhsing/rpopt/degprof/logs/%x_%j.err
# adds presolve_cost (plain release, line tables) to ~/rpopt/degprof/bin; same node-local persistent target as build.sbatch
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-degprof-build
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
H=~/rpopt/degprof
cd $H/src/ppopt_rs
timeout 20m cargo build --release --example presolve_cost 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/presolve_cost $H/bin/presolve_cost
md5sum $H/bin/*
