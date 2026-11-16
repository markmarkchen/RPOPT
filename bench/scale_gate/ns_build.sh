#!/bin/bash
#SBATCH --job-name=ns_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:40:00
#SBATCH --output=/scratch/negishi/hsuhsing/num-scale/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/num-scale/logs/%x_%j.err
# usage: sbatch ns_build.sh <tag> <binary>...   builds src/<tag> (gate profile) and copies the binaries to bin/<tag>
set -euo pipefail
TAG=$1; shift
W=/scratch/negishi/hsuhsing/num-scale
S=$W/src/$TAG
mkdir -p $W/bin/$TAG
cd $S
find $S -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/num-scale-target
for b in "$@"; do
  case $b in test:*) cargo test --profile gate --no-run --test "${b#test:}" 2>&1 | tail -3 ;; *) cargo build --profile gate --example $b ;; esac
done
for b in "$@"; do case $b in test:*) ;; *) cp $CARGO_TARGET_DIR/gate/examples/$b $W/bin/$TAG/$b ;; esac; done
md5sum $W/bin/$TAG/* 
