#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_bcensus_build --exclude=a420 -o /home/hsuhsing/rpopt/bcensus/logs/%x_%j.out -e /home/hsuhsing/rpopt/bcensus/logs/%x_%j.err
# One cargo call builds build_census (release, feature build_census) in a private node-local target directory (no singleton needed).
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-bcensus-$SLURM_JOB_ID
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
H=~/rpopt/bcensus
mkdir -p $H/bin
cd $H/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --release --features build_census --example build_census 2>&1 | tail -3
cp $CARGO_TARGET_DIR/release/examples/build_census $H/bin/build_census
md5sum $H/bin/build_census
rm -rf $CARGO_TARGET_DIR
