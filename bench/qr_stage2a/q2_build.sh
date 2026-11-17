#!/bin/bash
#SBATCH --job-name=q2_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%j.err
# usage: sbatch q2_build.sh <tag main|q2> [tests] [rs]
# Builds src-<tag> in a node-local /tmp target. Gate profile: region_hash, walk_scale, scale_variants (and with `tests` the lib and mplcp_* test binaries,
# with `rs` region_hash with the radius_split counters as gate_rs/region_hash); release (fat LTO): region_hash for the timing. Binaries go to bin/<tag>/.
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage2a
TAG=$1; shift
T=/tmp/$USER-q2-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/release $W/bin/$TAG/tests $W/bin/$TAG/gate_rs
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 20m cargo build --profile gate --example region_hash --example walk_scale --example scale_variants
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $T/gate/examples/scale_variants $W/bin/$TAG/gate/
for opt in "$@"; do
  case $opt in
    tests)
      timeout 20m cargo test --profile gate --no-run --lib --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test mplcp_tableau_law --test mplcp_undecided
      for f in $(find $T/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'rpopt-*' -o -name 'mplcp_*' \) ! -name '*.d' ! -name '*.rlib' ! -name '*.so'); do
        cp $f $W/bin/$TAG/tests/
      done ;;
    rs)
      timeout 20m cargo build --profile gate --features radius_split --example region_hash
      cp $T/gate/examples/region_hash $W/bin/$TAG/gate_rs/ ;;
  esac
done
timeout 25m cargo build --release --example region_hash
cp $T/release/examples/region_hash $W/bin/$TAG/release/
md5sum $W/bin/$TAG/*/*
rm -rf $T
