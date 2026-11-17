#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 --exclude=a420 -J bs_plain -o /home/hsuhsing/rpopt/build-speed/logs/%x_%j.out -e /home/hsuhsing/rpopt/build-speed/logs/%x_%j.err
# the pipeline before build_cached.sh: plain cold cargo build in a private node-local dir. usage: sbatch plain_build.sbatch <src-dir> <profile> <example>...
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
export CC=gcc CXX=g++
S=$(cd "$1" && pwd); P=$2; shift 2
B=/tmp/$USER-plain-$SLURM_JOB_ID; mkdir -p "$B"; trap 'rm -rf "$B"' EXIT
cp -r "$S" "$B/src"; cd "$B/src"
export CARGO_BUILD_JOBS=$SLURM_CPUS_PER_TASK CARGO_TARGET_DIR=$B/target
A=(); for e in "$@"; do A+=(--example "$e"); done
s=$(date +%s)
timeout 20m cargo build --profile $P "${A[@]}"
echo "PLAIN WALL $(( $(date +%s) - s )) s"
mkdir -p $HOME/rpopt/build-speed/plain/$P
for e in "$@"; do cp "$B/target/$P/examples/$e" $HOME/rpopt/build-speed/plain/$P/$e; done
