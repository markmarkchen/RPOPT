#!/bin/bash
#SBATCH --job-name=bs_measure
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:25:00
#SBATCH --exclude=a420
#SBATCH --output=/home/hsuhsing/rpopt/build-speed/logs/%x_%j.out
#SBATCH --error=/home/hsuhsing/rpopt/build-speed/logs/%x_%j.err
# Build-time measurement of one profile, in a private node-local directory:
#   sbatch --export=ALL,PROFILE=gate,LINKER=default bs_measure.sh
# PROFILE: gate | ab | release.  LINKER: default | gold | mold | lld (RUSTFLAGS, so deps rebuild too; an exported RUSTFLAGS replaces
# the flags of .cargo/config.toml, hence target-cpu=native is repeated here).
# Cold build, then a build after a one-line change in src/algorithms/mplcp.rs; both with --timings.
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
export CC=gcc CXX=g++
P=${PROFILE:?}; L=${LINKER:-default}
R=$HOME/rpopt/build-speed
B=/tmp/$USER-bs-$SLURM_JOB_ID
mkdir -p "$B"; trap 'rm -rf "$B"' EXIT
cp -r "$R/src/main" "$B/src"; cd "$B/src"
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK CARGO_TARGET_DIR=$B/target
case $L in
  gold) export RUSTFLAGS="-C target-cpu=native -C link-arg=-fuse-ld=gold" ;;
  mold) export RUSTFLAGS="-C target-cpu=native -C link-arg=-B$R/tools/mold/libexec/mold" ;;
  lld)  export RUSTFLAGS="-C target-cpu=native -C link-arg=-fuse-ld=lld" ;;
esac
EX="--example region_hash --example mplcp_bench"
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg) profile $P linker $L"
t() { local s=$(date +%s.%N); "$@" >> "$B/log.txt" 2>&1 || { tail -15 "$B/log.txt" >&2; echo "BUILD FAILED" >&2; exit 1; }; echo "$(echo "$(date +%s.%N) - $s" | bc)"; }
cold=$(t timeout 20m cargo build --profile $P $EX --timings)
cp "$B/target/cargo-timings/cargo-timing.html" "$R/out/timing_${P}_${L}_cold_$SLURM_JOB_ID.html"
echo "COLD $P $L $cold s"
# one-line change: a new unused public function at the end of the file
echo "#[allow(dead_code)] pub fn __bs_probe_${SLURM_JOB_ID}() -> u32 { ${SLURM_JOB_ID} }" >> src/algorithms/mplcp.rs
touch src/algorithms/mplcp.rs
one=$(t timeout 20m cargo build --profile $P $EX --timings)
cp "$B/target/cargo-timings/cargo-timing.html" "$R/out/timing_${P}_${L}_one_$SLURM_JOB_ID.html"
echo "ONELINE $P $L $one s"
# second distinct change (a semantic one): tells incremental repeat cost
sed -i 's/__bs_probe_/__bs_probe2_/' src/algorithms/mplcp.rs
one2=$(t timeout 20m cargo build --profile $P $EX)
echo "ONELINE2 $P $L $one2 s"
tail -3 "$B/log.txt"
