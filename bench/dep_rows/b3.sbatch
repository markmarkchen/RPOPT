#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=2 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/dd/logs/%x_%j.out -e /home/hsuhsing/rpopt/dd/logs/%x_%j.err
# release examples dep_rows, dep_locate, region_hash of the final source (suffix n), and the test binary tests/dep_rows.rs (gate profile)
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/$USER-dd-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/dd/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
B=~/rpopt/dd/bin; mkdir -p $B
timeout 20m cargo build --release --example dep_rows --example dep_locate --example region_hash 2>&1 | tail -2
for e in dep_rows dep_locate region_hash; do cp $CARGO_TARGET_DIR/release/examples/$e $B/${e}_n; done
timeout 20m cargo test --profile gate --test dep_rows --no-run 2>&1 | tail -3
cp $(ls -t $CARGO_TARGET_DIR/gate/deps/dep_rows-* | grep -v '\.d$' | head -1) $B/test_dep_rows
md5sum $B/*_n $B/test_dep_rows
