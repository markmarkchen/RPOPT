#!/bin/bash
#SBATCH --job-name=r1c_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%j.out
# usage: sbatch build.sbatch <tag> <gate|release>   sources in ~/rpopt/rank1cost/src/<tag>, binaries to ~/rpopt/rank1cost/bins/<tag>-<mode>
#   gate:    region_hash, walk_scale, and (tag new) the mplcp / rank-1 / layer-1 test binaries
#   count:   gap_ledger only (counters)
#   release: r1c_pair and gap_ledger (feature radius_split, counters), tag new only
set -euo pipefail
tag=$1
mode=$2
src=$HOME/rpopt/rank1cost/src/$tag/ppopt_rs
dst=$HOME/rpopt/rank1cost/bins/$tag-$mode
export CARGO_BUILD_JOBS=${SLURM_CPUS_PER_TASK}
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/rank1cost/target-$tag
cd "$src"
find src examples tests -type f -exec touch {} +
mkdir -p "$dst"
if [ "$mode" = gate ]; then
  cargo build --profile gate --example region_hash --example walk_scale
  cp "$CARGO_TARGET_DIR/gate/examples/region_hash" "$CARGO_TARGET_DIR/gate/examples/walk_scale" "$dst/"
  if [ "$tag" = new ]; then
    cargo test --profile gate --no-run --lib --test mplcp_certificate --test mplcp_rows --test mplcp_tableau_law --test mplcp_undecided --test mplp_lex_enum --message-format=json 2>/dev/null | grep -o '"executable":"[^"]*"' | cut -d'"' -f4 > "$dst/exes.txt"
    while read -r e; do cp "$e" "$dst/test_$(basename "$e" | sed 's/-[0-9a-f]*$//')"; done < "$dst/exes.txt"
  fi
elif [ "$mode" = count ]; then
  cargo build --release --features radius_split --example gap_ledger
  cp "$CARGO_TARGET_DIR/release/examples/gap_ledger" "$dst/"
else
  cargo build --release --example r1c_pair
  cp "$CARGO_TARGET_DIR/release/examples/r1c_pair" "$dst/"
  cargo build --release --features radius_split --example gap_ledger
  cp "$CARGO_TARGET_DIR/release/examples/gap_ledger" "$dst/"
fi
md5sum "$dst"/* | tee "$dst/md5.txt"
echo built "$dst"
