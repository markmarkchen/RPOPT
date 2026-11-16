#!/bin/bash
#SBATCH --job-name=rpopt_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%j.out
# usage: sbatch build_one.sbatch <tag> <profile> <example>: builds one more example of an already built source tag into bins/<tag>-<profile>
set -euo pipefail
tag=$1
prof=$2
ex=$3
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/walk-fix/target-$tag
cd "$HOME/rpopt/walk-fix/src/$tag"
find src examples -type f -exec touch {} +
cargo build --profile "$prof" -j 8 --example "$ex"
mkdir -p "$HOME/rpopt/walk-fix/bins/$tag-$prof"
cp "$CARGO_TARGET_DIR/$prof/examples/$ex" "$HOME/rpopt/walk-fix/bins/$tag-$prof/"
echo built "$ex"
