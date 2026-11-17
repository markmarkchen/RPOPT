#!/bin/bash
#SBATCH --job-name=tpf_build
#SBATCH --dependency=singleton
#SBATCH --exclude=a420
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%j.out
# usage: sbatch build_both.sbatch   (one job builds both trees: src/main3 = the baseline, src/fix = the branch with its tests)
# sources extracted with tar -m; binaries to bin/<tag>/{gate,tests}; built in node-local /tmp, removed on exit; no release build.
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
T=/tmp/$USER-tpf-$SLURM_JOB_ID
trap 'rm -rf "$T"' EXIT
export CC=gcc CXX=g++  # the batch environment can carry CC=mpicc, which the nodes lack
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
for TAG in main3 fix; do
  export CARGO_TARGET_DIR=$T/$TAG
  mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/tests
  cd $W/src/$TAG
  find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
  timeout 20m cargo build --profile gate --example region_hash --example walk_scale --example scale_variants
  cp $T/$TAG/gate/examples/region_hash $T/$TAG/gate/examples/walk_scale $T/$TAG/gate/examples/scale_variants $W/bin/$TAG/gate/
  if [ "$TAG" = fix ]; then
    timeout 20m cargo test --profile gate --no-run --test scale_tol --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test weakly_active --test duplicate_rows
    for n in scale_tol mplcp_certificate mplcp_facet_pair mplcp_rows weakly_active duplicate_rows; do
      cp "$(ls -t $T/$TAG/gate/deps/$n-* | grep -v '\.d$' | head -n 1)" $W/bin/$TAG/tests/$n
    done
    LIBEXE=$(timeout 20m cargo test --profile gate --no-run --lib 2>&1 | sed -n 's/.*Executable unittests src\/lib.rs (\(.*\))/\1/p' | head -n 1)
    cp "$LIBEXE" $W/bin/$TAG/tests/lib
  fi
done
md5sum $W/bin/*/*/*
