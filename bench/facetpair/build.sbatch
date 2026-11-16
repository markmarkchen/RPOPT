#!/bin/bash
#SBATCH --job-name=fpf_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/facetpair/logs/%x_%j.out
# usage: sbatch build.sbatch <tag> <profile> [tests]   (source in ~/rpopt/facetpair/src/<tag>/ppopt_rs; binaries to ~/rpopt/facetpair/bins/<tag>-<profile>)
set -euo pipefail
tag=$1; prof=$2; tests=${3:-}
src=$HOME/rpopt/facetpair/src/$tag/ppopt_rs
dst=$HOME/rpopt/facetpair/bins/$tag-$prof
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/facetpair/target_fix
cd "$src"
find src examples tests -type f -exec touch {} +
touch Cargo.toml Cargo.lock
mkdir -p "$dst"
if [ "$prof" = release ]; then BINS="region_hash"; else BINS="region_hash walk_scale"; fi
EX=""; for b in $BINS; do EX="$EX --example $b"; done
cargo build --profile "$prof" -j 8 $EX
for b in $BINS; do cp "$CARGO_TARGET_DIR/$prof/examples/$b" "$dst/"; done
if [ -n "$tests" ]; then
  TS="mplcp_facet_pair mplcp_undecided mplcp_certificate mplcp_rows mplcp_tableau_law lp_status"
  T=""; for t in $TS; do T="$T --test $t"; done
  cargo test --profile "$prof" -j 8 --no-run $T
  mkdir -p "$dst/tests"
  for t in $TS; do cp "$(ls -t $CARGO_TARGET_DIR/$prof/deps/$t-* | grep -v '\.d$' | head -1)" "$dst/tests/$t"; done
fi
md5sum "$dst"/*
