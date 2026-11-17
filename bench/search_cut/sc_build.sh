#!/bin/bash
#SBATCH --job-name=sc_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.err
# usage: sbatch sc_build.sh <tag> [tests] [prof]
# Builds src-<tag> in a node-local /tmp target. Always: gate region_hash, walk_scale, scale_variants and release region_hash (fat LTO, timing).
# `tests`: the lib and mplcp_* test binaries (gate). `prof`: examples/flame_solve with [profile.profiling] (callgrind).
set -euo pipefail
export CC=gcc CXX=g++
W=/scratch/negishi/hsuhsing/search-cut
TAG=$1; shift
T=/tmp/$USER-sc-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/release $W/bin/$TAG/tests $W/bin/$TAG/prof
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
for opt in "$@"; do
  case $opt in
    prof)
      timeout 8m cargo build --profile profiling --example flame_solve
      cp $T/profiling/examples/flame_solve $W/bin/$TAG/prof/ ;;
    tests)
      timeout 8m cargo test --profile gate --no-run --lib --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test mplcp_search_cut --test mplcp_tableau_law --test mplcp_undecided
      for f in $(find $T/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'rpopt-*' -o -name 'mplcp_*' \) ! -name '*.d' ! -name '*.rlib' ! -name '*.so'); do
        cp $f $W/bin/$TAG/tests/
      done ;;
  esac
done
timeout 6m cargo build --profile gate --example region_hash --example walk_scale --example scale_variants
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $T/gate/examples/scale_variants $W/bin/$TAG/gate/
timeout 9m cargo build --release --example region_hash
cp $T/release/examples/region_hash $W/bin/$TAG/release/
md5sum $W/bin/$TAG/*/*
rm -rf $T
