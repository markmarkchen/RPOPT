#!/bin/bash
#SBATCH --job-name=q1_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%j.err
# usage: sbatch q1_build.sh <tag main|q1> [tests]
# Builds src-<tag> in a node-local /tmp target: gate profile (region_hash, walk_scale, optionally the targeted test binaries)
# and release profile (region_hash, fat LTO, for timing). Binaries go to bin/<tag>/{gate,release,tests}.
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage1
TAG=$1
WITH_TESTS=${2:-}
T=/tmp/$USER-q1-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/release $W/bin/$TAG/tests
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 20m cargo build --profile gate --example region_hash --example walk_scale
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $W/bin/$TAG/gate/
if [ -n "$WITH_TESTS" ]; then
  timeout 20m cargo test --profile gate --no-run --lib --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test mplcp_tableau_law --test mplcp_undecided
  for f in $(find $T/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'rpopt-*' -o -name 'mplcp_*' \) ! -name '*.d' ! -name '*.rlib' ! -name '*.so'); do
    cp $f $W/bin/$TAG/tests/
  done
fi
timeout 25m cargo build --release --example region_hash
cp $T/release/examples/region_hash $W/bin/$TAG/release/
md5sum $W/bin/$TAG/*/*
rm -rf $T
