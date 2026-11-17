#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=4 --mem=3800M --time=00:25:00 -J rp_build --dependency=singleton --exclude=a420 -o /home/hsuhsing/rpopt/pdcut/logs/%x_%j.out -e /home/hsuhsing/rpopt/pdcut/logs/%x_%j.err
# Targeted tests of the presolve-cut fixes: builds the test binaries of ~/rpopt/pdcut/C (gate profile, persistent node-local target), then submits
# one 1-CPU task that runs tests/presolve.rs and the lib tests of src/program.rs (two_stage_tests, certificate_tests) with --test-threads=1.
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=/tmp/$USER-pdcut-build
W=~/rpopt/pdcut/tests; mkdir -p $W
cd ~/rpopt/pdcut/C/ppopt_rs
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 20m cargo test --profile gate --lib --test presolve --no-run --message-format=json 2> $W/build.err | grep '"test":true' | grep '"executable":"' | sed 's/.*"executable":"\([^"]*\)".*/\1/' | sort -u > $W/exes.txt
cat $W/exes.txt
rm -f $W/lib_bin $W/presolve_bin
while read -r e; do case $(basename $e) in presolve-*) cp $e $W/presolve_bin;; rpopt-*) cp $e $W/lib_bin;; esac; done < $W/exes.txt
ls -l $W
for v in $(env | grep -o '^\(SLURM\|SBATCH\)_[A-Z_]*'); do unset "$v"; done
sbatch --parsable -A rkhir -p cpu -c 1 --mem=1900M -t 00:20:00 --exclude=a420 -J pdc_tests -o $W/run_%j.out -e $W/run_%j.err --wrap "cd ~/rpopt/pdcut/C/ppopt_rs; $W/presolve_bin --test-threads=1; $W/lib_bin program:: --test-threads=1"
