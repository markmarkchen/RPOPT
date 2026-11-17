#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J bb_build --dependency=singleton --exclude=a420 -o /scratch/negishi/hsuhsing/buildan_b/logs/%x_%j.out -e /scratch/negishi/hsuhsing/buildan_b/logs/%x_%j.err
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/buildan_b
B=/tmp/$USER-bb-$SLURM_JOB_ID
trap 'rm -rf $B' EXIT
export CC=gcc CXX=g++
mkdir -p $B/src/ppopt_rs && cd $B/src/ppopt_rs
tar -m -xzf $D/bb_src.tgz
export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=$B/target
timeout 20m cargo build --release --features kdump --example kdump_capture --example kernel_replay 2>&1 | tail -3
cp $B/target/release/examples/kdump_capture $B/target/release/examples/kernel_replay $D/bin/
md5sum $D/bin/*
