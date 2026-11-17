#!/bin/bash
#SBATCH --job-name=rp_build
#SBATCH --dependency=singleton
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%j.err
# usage: sbatch r1p_build.sh <tag>   builds src-<tag>: examples/build_profile with feature radius_split (release), the facet-class split, into bin/<tag>/rs/
set -euo pipefail
export CC=gcc CXX=g++
W=/scratch/negishi/hsuhsing/search-cut
TAG=$1
T=/tmp/$USER-r1p-$SLURM_JOB_ID
export CARGO_TARGET_DIR=$T
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK
mkdir -p $W/bin/$TAG/rs
cd $W/src-$TAG
find . -type f \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" \) -exec touch {} +
timeout 20m cargo build --release --features radius_split --example build_profile
cp $T/release/examples/build_profile $W/bin/$TAG/rs/
md5sum $W/bin/$TAG/rs/*
rm -rf $T
