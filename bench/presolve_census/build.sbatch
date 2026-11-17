#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/presolve-census/logs/%x_%j.out -e /home/hsuhsing/rpopt/presolve-census/logs/%x_%j.err
# release build of examples/presolve_census (node-local target, 1 CPU per compile job). Sources in ~/rpopt/presolve-census/src, binary to ~/rpopt/presolve-census/bin.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-pc-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/presolve-census/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
mkdir -p ~/rpopt/presolve-census/bin
timeout 20m cargo build --release --example presolve_census 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/presolve_census ~/rpopt/presolve-census/bin/presolve_census
md5sum ~/rpopt/presolve-census/bin/presolve_census
