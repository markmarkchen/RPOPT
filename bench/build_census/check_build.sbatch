#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_bc2_build --exclude=a420 -o /home/hsuhsing/rpopt/build-census-2/logs/%x_%j.out -e /home/hsuhsing/rpopt/build-census-2/logs/%x_%j.err
# One cargo call builds infeasible_exit_check (gate profile, untimed work) in a private node-local target directory (no singleton needed).
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-bc2-$SLURM_JOB_ID
H=~/rpopt/build-census-2
mkdir -p $H/bin
cd $H/src/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --profile gate --example infeasible_exit_check 2>&1 | tail -3
cp $CARGO_TARGET_DIR/gate/examples/infeasible_exit_check $H/bin/infeasible_exit_check
md5sum $H/bin/infeasible_exit_check
rm -rf $CARGO_TARGET_DIR
