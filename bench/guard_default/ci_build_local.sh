#!/bin/bash
#SBATCH --job-name=rp_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --exclude=a420
#SBATCH --output=/home/hsuhsing/rpopt/ci/logs/%x_%j.out
#SBATCH --error=/home/hsuhsing/rpopt/ci/logs/%x_%j.err
# ~/rpopt/ci/ci_build.sh with a node-local target directory (the Lustre target dir stalled builds), plus the binaries of the guard-default gate:
# gate-profile region_hash (-> ~/rpopt/guard-default/bin/region_hash_gate) and release region_hash (-> region_hash_rel, for the paired time).
#   sbatch ci_build_local.sh <tag>   (source in ~/rpopt/ci/src/<tag>; the test array and merge job are submitted as in ci_build.sh)
set -euo pipefail
TAG=$1
C=$HOME/rpopt/ci
S=$C/src/$TAG
W=$C/run/$TAG
G=$HOME/rpopt/guard-default
rm -rf "$W"
mkdir -p "$W/bin" "$W/out" "$C/logs" "$G/bin"
cd "$S"
find "$S" -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=${SLURM_CPUS_PER_TASK}
export CARGO_TARGET_DIR=/tmp/$USER-gd-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
timeout 20m cargo test --profile gate --no-run --message-format=json 2> "$W/build.err" \
  | grep '"test":true' | grep '"executable":"' | sed 's/.*"executable":"\([^"]*\)".*/\1/' | sort -u > "$W/executables.txt"
: > "$W/manifest.txt"
while read -r exe; do
  b=$(basename "$exe")
  cp "$exe" "$W/bin/$b"
  { "$W/bin/$b" --list --format=terse 2>/dev/null || true; } | sed -n 's/: test$//p' | while read -r t; do echo "$b $t" >> "$W/manifest.txt"; done
done < "$W/executables.txt"
N=$(wc -l < "$W/manifest.txt")
echo "tag $TAG: $(wc -l < "$W/executables.txt") test binaries, $N tests"
[ "$N" -gt 0 ] || { echo "no tests listed"; exit 1; }
timeout 20m cargo build --profile gate --example region_hash 2>&1 | tail -2
cp $CARGO_TARGET_DIR/gate/examples/region_hash $G/bin/region_hash_gate
if ! timeout 20m cargo check --profile gate --features lp_census --examples > "$W/census_check.txt" 2>&1; then echo "CENSUS FEATURE BUILD FAILED (see census_check.txt)" > "$W/census_check.flag"; fi
timeout 20m cargo build --release --example region_hash 2>&1 | tail -2
cp $CARGO_TARGET_DIR/release/examples/region_hash $G/bin/region_hash_rel
md5sum $G/bin/region_hash_*
for v in $(env | grep -o '^\(SLURM\|SBATCH\)_[A-Z_]*'); do unset "$v"; done
a=$(sbatch --parsable --array=0-$((N - 1)) --exclude=a420 "$C/ci_test.sh" "$TAG")
m=$(sbatch --parsable --dependency=afterany:$a "$C/ci_merge.sh" "$TAG")
echo "test array $a merge $m"
