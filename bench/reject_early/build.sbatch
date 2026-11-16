#!/bin/bash
#SBATCH --job-name=rf_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rejectfix/logs/%x_%j.out
# usage: sbatch build.sbatch <tag> <profile>   (source in ~/rpopt/rejectfix/src/<tag>)
set -euo pipefail
tag=$1; prof=$2
src=$HOME/rpopt/rejectfix/src/$tag/ppopt_rs
dst=$HOME/rpopt/rejectfix/bins/$tag-$prof
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/rejectfix
cd "$src"
find src examples -type f -exec touch {} +
touch Cargo.toml Cargo.lock
# gate: every binary the gate needs; release (timing): region_hash only, built on its own
if [ "$prof" = release ]; then BINS="region_hash"; else BINS="region_hash extra_regions_sol walk_scale"; fi
EX=""; for b in $BINS; do EX="$EX --example $b"; done
cargo build --profile "$prof" -j 8 $EX
d=$CARGO_TARGET_DIR/$prof/examples
mkdir -p "$dst"
for b in $BINS; do cp "$d/$b" "$dst/"; done
md5sum "$dst"/*
