#!/bin/bash
#SBATCH --job-name=ls_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%j.err
# usage: sbatch build.sh <tag main|new> [tests]
# Builds /scratch/negishi/hsuhsing/lp-stall/src-<tag> in a node-local /tmp target (timeout 20m per cargo call). Gate profile: region_hash, walk_scale (and with
# `tests` the lib and the LP and certificate test binaries); release (fat LTO): region_hash for the timing. Binaries go to bin/<tag>/{gate,release,tests}/.
set -euo pipefail
export CC=gcc CXX=g++
W=/scratch/negishi/hsuhsing/lp-stall
TAG=$1; shift
T=/tmp/$USER-ls-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/release $W/bin/$TAG/tests $W/logs
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 20m cargo build --profile gate --example region_hash --example walk_scale
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $W/bin/$TAG/gate/
for opt in "$@"; do
  case $opt in
    tests)
      timeout 20m cargo test --profile gate --no-run --lib --test lp_status --test mplcp_certificate --test mplcp_undecided --test lp_stall
      for f in $(find $T/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'rpopt-*' -o -name 'lp_status-*' -o -name 'mplcp_certificate-*' -o -name 'mplcp_undecided-*' -o -name 'lp_stall-*' \) ! -name '*.d' ! -name '*.rlib' ! -name '*.so'); do
        cp $f $W/bin/$TAG/tests/
      done ;;
  esac
done
timeout 20m cargo build --release --example region_hash --example lp_und
cp $T/release/examples/region_hash $T/release/examples/lp_und $W/bin/$TAG/release/
cp $T/release/examples/region_hash $W/bin/$TAG/release/region_hash2
md5sum $W/bin/$TAG/*/*
rm -rf $T
