#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J bl_build --dependency=singleton --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.err
# usage: sbatch --export=ALL,TAG=base bl_build.sbatch   (source $D/$TAG.tgz; binaries to $D/bin/$TAG/)
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/boxloops
B=/tmp/$USER-bl-$SLURM_JOB_ID
trap 'rm -rf $B' EXIT
export CC=gcc CXX=g++
mkdir -p $B/src && cd $B/src && tar -m -xzf $D/$TAG.tgz && cd ppopt_rs
export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=$B/target
mkdir -p $D/bin/$TAG
timeout 20m cargo build --profile profiling --features kdump --example kernel_replay --example kdump_capture 2>&1 | tail -2
cp $B/target/profiling/examples/kernel_replay $B/target/profiling/examples/kdump_capture $D/bin/$TAG/
if [ -z "${NOHASH:-}" ]; then
timeout 8m cargo build --profile profiling --example region_hash 2>&1 | tail -2
cp $B/target/profiling/examples/region_hash $D/bin/$TAG/region_hash
fi
md5sum $D/bin/$TAG/*
