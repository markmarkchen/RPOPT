#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/masses-build/logs/%x_%j.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%j.err
# usage: TAG=<tag> sbatch --export=ALL build.sbatch [guard]   builds from ~/rpopt/masses-build/src: flame_solve (profiling profile, uninstrumented), build_profile (release + radius_split),
# sc_time (release), and with `guard` the gate-profile region_hash and walk_scale. Binaries are named <name>_<TAG> (default g1).
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-mb-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
H=~/rpopt/masses-build
TAG=${TAG:-g1}
mkdir -p $H/bin
cd $H/src
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
timeout 20m cargo build --profile profiling --example flame_solve 2>&1 | tail -2
cp $T/profiling/examples/flame_solve $H/bin/flame_solve_$TAG
timeout 20m cargo build --release --features radius_split --example build_profile 2>&1 | tail -2
cp $T/release/examples/build_profile $H/bin/build_profile_$TAG
timeout 20m cargo build --release --example sc_time 2>&1 | tail -2
cp $T/release/examples/sc_time $H/bin/sc_time_$TAG
if [ "${1:-}" = guard ]; then
  timeout 20m cargo build --profile gate --example region_hash --example walk_scale 2>&1 | tail -2
  cp $T/gate/examples/region_hash $H/bin/region_hash_$TAG
  cp $T/gate/examples/walk_scale $H/bin/walk_scale_$TAG
fi
md5sum $H/bin/*_$TAG
