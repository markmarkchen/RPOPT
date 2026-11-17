#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/masses-build/logs/%x_%j.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%j.err
# usage: sbatch build3.sbatch   builds the gate-profile test binaries mplcp_guard_frac and mplcp_search_cut into ~/rpopt/masses-build/bin/tests/
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-mb-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
H=~/rpopt/masses-build
mkdir -p $H/bin/tests
cd $H/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo test --profile gate --no-run --test mplcp_guard_frac --test mplcp_search_cut 2>&1 | tail -4
for f in $(find $CARGO_TARGET_DIR/gate/deps -maxdepth 1 -type f -perm -u+x \( -name 'mplcp_guard_frac-*' -o -name 'mplcp_search_cut-*' \) ! -name '*.d'); do
  cp $f $H/bin/tests/
done
ls -l $H/bin/tests
