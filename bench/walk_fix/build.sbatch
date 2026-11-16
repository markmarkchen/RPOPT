#!/bin/bash
#SBATCH --job-name=rpopt_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%j.out
# usage: sbatch build.sbatch <tag> <profile>   (sources in ~/rpopt/walk-fix/src/<tag>; binaries to ~/rpopt/walk-fix/bins/<tag>-<profile>)
set -euo pipefail
tag=$1
prof=${2:-gate}
src=$HOME/rpopt/walk-fix/src/$tag
dst=$HOME/rpopt/walk-fix/bins/$tag-$prof
if [ -x "$dst/walk_scale" ] && [ -x "$dst/region_hash" ]; then echo cached; exit 0; fi
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/walk-fix/target
cd "$src"
# sources are extracted before a queued build runs: make them newer than the artifacts of earlier builds in a shared target dir
find src examples -type f -exec touch {} +
cargo build --profile "$prof" -j 8 --example walk_scale --example region_hash --example pair_check --example set_audit --example audit_solve --example mplcp_bench
d=$CARGO_TARGET_DIR/$prof/examples
mkdir -p "$dst"
for b in walk_scale region_hash pair_check set_audit audit_solve mplcp_bench; do cp "$d/$b" "$dst/"; done
echo built "$dst"
