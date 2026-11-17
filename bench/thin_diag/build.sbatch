#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J td_build --exclude=a420 -o /home/hsuhsing/rpopt/thin-diag/logs/%x_%j.out -e /home/hsuhsing/rpopt/thin-diag/logs/%x_%j.err
# Builds degen_profile (release + feature degen_profile, line tables) from ~/rpopt/thin-diag/src/ppopt_rs into ~/rpopt/thin-diag/bin.
# Private node-local target directory (cannot clash with other builds), one CPU per compile job, so no singleton. .cargo/config.toml (target-cpu=native) is copied with the sources.
# The plain alg_time binary is the one of the masses profile (~/rpopt/massprof/bin/alg_time, same sources, default path untouched by this branch): copied, not rebuilt.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-thindiag-$SLURM_JOB_ID
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
H=~/rpopt/thin-diag
mkdir -p $H/bin
cd $H/src/ppopt_rs
test -f .cargo/config.toml
timeout 20m cargo build --release --features degen_profile --example degen_profile 2>&1 | tail -3
cp $CARGO_TARGET_DIR/release/examples/degen_profile $H/bin/degen_profile
cp ~/rpopt/massprof/bin/alg_time $H/bin/alg_time
rm -rf $CARGO_TARGET_DIR
md5sum $H/bin/*
