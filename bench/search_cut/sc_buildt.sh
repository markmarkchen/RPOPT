#!/bin/bash
#SBATCH --job-name=sc_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.err
# usage: sbatch sc_buildt.sh <tag>   release (fat LTO) build of examples/sc_time only, from src-<tag> (node-local /tmp target); binary to bin/<tag>/release/sc_time
set -euo pipefail
export CC=gcc CXX=g++
W=/scratch/negishi/hsuhsing/search-cut
TAG=$1
T=/tmp/$USER-sct-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/release
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 9m cargo build --release --example sc_time
cp $T/release/examples/sc_time $W/bin/$TAG/release/
md5sum $W/bin/$TAG/release/*
rm -rf $T
