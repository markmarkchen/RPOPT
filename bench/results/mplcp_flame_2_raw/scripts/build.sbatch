#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:40:00 -J df_build --dependency=singleton -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%j.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%j.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
T=/tmp/$USER-df-$SLURM_JOB_ID
trap 'rm -rf $T' EXIT
mkdir -p $T $R/bin; cd $T
tar -m -xf $R/src.tar
cd ppopt_rs
export CARGO_TARGET_DIR=$T/target CARGO_BUILD_JOBS=8
timeout 20m cargo build --profile profiling --example flame_solve 2>&1 | tail -3
timeout 20m cargo build --profile gate --features fb_diag --example fb_diag 2>&1 | tail -3
cp $T/target/profiling/examples/flame_solve $R/bin/
cp $T/target/gate/examples/fb_diag $R/bin/
md5sum $R/bin/*
