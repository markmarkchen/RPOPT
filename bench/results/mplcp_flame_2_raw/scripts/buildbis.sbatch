#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:50:00 -J df_build --dependency=singleton -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%j.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%j.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
T=/tmp/$USER-df-$SLURM_JOB_ID
trap 'rm -rf $T' EXIT
mkdir -p $T $R/binbis; cd $T
tar -m -xf $R/bis.tar
export CARGO_TARGET_DIR=$T/target CARGO_BUILD_JOBS=8
for c in 2f61a6b ed5a1e9 6e0eec4 b8e532f; do
  (cd $T/$c/ppopt_rs && timeout 20m cargo build --profile gate --example lemke_count 2>&1 | tail -1)
  cp $T/target/gate/examples/lemke_count $R/binbis/lemke_$c
done
md5sum $R/binbis/*
