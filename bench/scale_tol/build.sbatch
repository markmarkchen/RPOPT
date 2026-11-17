#!/bin/bash
#SBATCH --job-name=st_build
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=00:50:00
#SBATCH --output=/scratch/negishi/hsuhsing/scaletol/logs/%x_%j.out
# usage: sbatch build.sbatch <tag> <profile> <ex:name|test:name>...
# sources: /scratch/negishi/hsuhsing/scaletol/src/<tag>/ (extracted with tar -m); binaries to /scratch/negishi/hsuhsing/scaletol/bins/<tag>-<profile>/
# The build runs in node-local /tmp (Lustre target directories hang) and the directory is removed on exit.
set -euo pipefail
tag=$1; prof=$2; shift 2
W=/scratch/negishi/hsuhsing/scaletol
src=$W/src/$tag
dst=$W/bins/$tag-$prof
T=/tmp/$USER-st-$SLURM_JOB_ID
trap 'rm -rf "$T"' EXIT
mkdir -p "$T" "$dst" "$dst/tests"
export CARGO_TARGET_DIR=$T/target
cd "$src"
find src examples tests -type f -exec touch {} +
touch Cargo.toml Cargo.lock
for x in "$@"; do
  case $x in
    ex:*) timeout 20m cargo build --profile "$prof" -j 8 --example "${x#ex:}" ;;
    test:*) timeout 20m cargo test --profile "$prof" -j 8 --no-run --test "${x#test:}" ;;
  esac
done
for x in "$@"; do
  case $x in
    ex:*) cp "$T/target/$prof/examples/${x#ex:}" "$dst/" ;;
    test:*) n=${x#test:}; cp "$(ls -t $T/target/$prof/deps/$n-* | grep -v '\.d$' | head -1)" "$dst/tests/$n" ;;
  esac
done
md5sum "$dst"/* "$dst"/tests/* 2>/dev/null
