#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/sf/logs/%x_%j.out -e /home/hsuhsing/rpopt/sf/logs/%x_%j.err
# gate binaries (region_hash, walk_scale; gate profile) and the timing binary (ss_cpi; release) of the source in ~/rpopt/sf/src; MPLCP_SATFAST / set_satfast switches the change, so one binary serves both sides
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-sf-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/sf/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
S=${1:-sf}
timeout 20m cargo build --profile gate --example region_hash --example walk_scale 2>&1 | tail -1
cp $T/gate/examples/region_hash ~/rpopt/sf/bin/region_hash_$S
cp $T/gate/examples/walk_scale ~/rpopt/sf/bin/walk_scale_$S
timeout 20m cargo build --release --example ss_cpi 2>&1 | tail -1
cp $T/release/examples/ss_cpi ~/rpopt/sf/bin/ss_cpi_$S
md5sum ~/rpopt/sf/bin/*_$S
