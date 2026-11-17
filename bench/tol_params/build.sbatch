#!/bin/bash
#SBATCH --job-name=tpf_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%j.out
# usage: sbatch build.sbatch <tag main|tol> [tests]
# sources /scratch/negishi/hsuhsing/tolparams/src/<tag> (extracted with tar -m); binaries to bin/<tag>/{gate,release,tests}.
# Built in node-local /tmp (Lustre target directories hang), removed on exit.
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
TAG=$1
WITH_TESTS=${2:-}
T=/tmp/$USER-tpf-$SLURM_JOB_ID
trap 'rm -rf "$T"' EXIT
export CARGO_TARGET_DIR=$T
export CC=gcc CXX=g++  # the batch environment can carry CC=mpicc, which the nodes lack
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/release $W/bin/$TAG/tests
cd $W/src/$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 20m cargo build --profile gate --example region_hash --example walk_scale --example scale_variants
cp $T/gate/examples/region_hash $T/gate/examples/walk_scale $T/gate/examples/scale_variants $W/bin/$TAG/gate/
if [ -n "$WITH_TESTS" ]; then
  timeout 20m cargo test --profile gate --no-run --test scale_tol --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test weakly_active --test duplicate_rows
  for n in scale_tol mplcp_certificate mplcp_facet_pair mplcp_rows weakly_active duplicate_rows; do
    cp "$(ls -t $T/gate/deps/$n-* | grep -v '\.d$' | head -1)" $W/bin/$TAG/tests/$n
  done
  # the unit tests of the library (the dedupe test of mplcp)
  LIBEXE=$(timeout 20m cargo test --profile gate --no-run --lib 2>&1 | sed -n 's/.*Executable unittests src\/lib.rs (\(.*\))/\1/p' | head -1)
  cp "$LIBEXE" $W/bin/$TAG/tests/lib
fi
[ -n "${NO_RELEASE:-}" ] && { md5sum $W/bin/$TAG/tests/*; exit 0; }
timeout 25m cargo build --release --example region_hash
cp $T/release/examples/region_hash $W/bin/$TAG/release/
md5sum $W/bin/$TAG/*/*
