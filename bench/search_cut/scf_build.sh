#!/bin/bash
#SBATCH --job-name=scf_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.err
# usage: sbatch scf_build.sh   src-scf: test binaries with debug assertions on (gate profile + RUSTFLAGS), region_hash in the plain gate profile.
set -euo pipefail
export CC=gcc CXX=g++
W=/scratch/negishi/hsuhsing/search-cut
TAG=scf
T=/tmp/$USER-scf-$SLURM_JOB_ID
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/gate $W/bin/$TAG/tests
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
CARGO_TARGET_DIR=$T/dbg RUSTFLAGS="-C debug-assertions=on" timeout 9m cargo test --profile gate --no-run --lib --test mplcp_certificate --test mplcp_facet_pair --test mplcp_rows --test mplcp_search_cut --test mplcp_tableau_law --test mplcp_undecided
for f in $(find $T/dbg/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'rpopt-*' -o -name 'mplcp_*' \) ! -name '*.d' ! -name '*.rlib' ! -name '*.so'); do
  cp $f $W/bin/$TAG/tests/
done
CARGO_TARGET_DIR=$T/plain timeout 6m cargo build --profile gate --example region_hash
cp $T/plain/gate/examples/region_hash $W/bin/$TAG/gate/
md5sum $W/bin/$TAG/*/*
rm -rf $T
