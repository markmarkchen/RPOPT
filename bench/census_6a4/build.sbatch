#!/bin/bash
#SBATCH --job-name=c6_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/census-6a4/logs/%x_%j.out
# gate-profile builds of the two measurement binaries: lp_census (feature lp_census) and profile_split (feature radius_split)
set -euo pipefail
R=$HOME/rpopt/census-6a4
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/census-6a4
cd "$R/src"
find src examples -type f -exec touch {} +
mkdir -p "$R/bins"
cargo build --profile gate -j 8 --features lp_census --example lp_census
cp "$CARGO_TARGET_DIR/gate/examples/lp_census" "$R/bins/lp_census"
cargo build --profile gate -j 8 --features radius_split --example profile_split
cp "$CARGO_TARGET_DIR/gate/examples/profile_split" "$R/bins/profile_split_rs"
md5sum "$R/bins/"*
