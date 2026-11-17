#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J bl_build --dependency=singleton --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.err
# usage: sbatch --export=ALL,TAG=main0 bl_build2.sbatch : source $D/$TAG.tgz; region_hash, walk_scale and flame_solve (profiling profile, no kdump) to $D/bin/$TAG/
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/boxloops
B=/tmp/$USER-bl-$SLURM_JOB_ID
trap 'rm -rf $B' EXIT
export CC=gcc CXX=g++
mkdir -p $B/src && cd $B/src && tar -m -xzf $D/$TAG.tgz && cd ppopt_rs
export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=$B/target
mkdir -p $D/bin/$TAG
timeout 20m cargo build --profile profiling --example region_hash --example walk_scale --example flame_solve 2>&1 | tail -2
cp $B/target/profiling/examples/region_hash $B/target/profiling/examples/walk_scale $B/target/profiling/examples/flame_solve $D/bin/$TAG/
md5sum $D/bin/$TAG/*
