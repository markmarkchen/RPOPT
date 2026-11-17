#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/masses-build/logs/%x_%j.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%j.err
# usage: TAG=<tag> sbatch --export=ALL build2.sbatch   builds the gate-profile box_rows_diff (row comparison of the chain against the shared builder) from ~/rpopt/masses-build/src
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-mb-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
H=~/rpopt/masses-build
TAG=${TAG:-g1}
cd $H/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo build --profile gate --example box_rows_diff 2>&1 | tail -2
cp $CARGO_TARGET_DIR/gate/examples/box_rows_diff $H/bin/box_rows_diff_$TAG
md5sum $H/bin/box_rows_diff_$TAG
