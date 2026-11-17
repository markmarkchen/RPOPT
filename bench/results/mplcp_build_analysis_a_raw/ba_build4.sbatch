#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J ba_build --dependency=singleton --exclude=a420 -o /scratch/negishi/hsuhsing/buildan/logs/%x_%j.out -e /scratch/negishi/hsuhsing/buildan/logs/%x_%j.err
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/buildan
B=/tmp/$USER-ba-$SLURM_JOB_ID
trap 'rm -rf $B' EXIT
export CC=gcc CXX=g++
mkdir -p $B/src/ppopt_rs && cd $B/src/ppopt_rs
tar -m -xzf $D/ba_src2.tgz
export CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=$B/target
timeout 20m cargo build --release --example gap_ledger --features radius_split 2>&1 | tail -2
cp $B/target/release/examples/gap_ledger $D/bin/
timeout 20m cargo build --release --example lp_census --features lp_census 2>&1 | tail -2
cp $B/target/release/examples/lp_census $D/bin/
timeout 20m cargo build --profile profiling --example flame_solve 2>&1 | tail -2
cp $B/target/profiling/examples/flame_solve $D/bin/
md5sum $D/bin/*
timeout 20m cargo build --release --example hwc_pair --features hwc 2>&1 | tail -2
cp $B/target/release/examples/hwc_pair $D/bin/hwc_pair
