#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:40:00 --exclude=a420 -J sat-fast-on-tests-build -o /home/hsuhsing/rpopt/sat-fast-on/logs/%x_%j.out -e /home/hsuhsing/rpopt/sat-fast-on/logs/%x_%j.err
# Gate-profile test binaries (lib, box_118, box_cut, mplcp_guard_frac) of ~/rpopt/sat-fast-on/src-br in a private node-local target dir (build_cached.sh builds examples only),
# and the manifest "<binary> <test name>" (boxlp:: lib tests, every test of the four integration tests), as ci_build.sh does it.
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-cst-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
H=~/rpopt/sat-fast-on
W=$H/tests; rm -rf $W; mkdir -p $W/bin $W/out
cd $H/src-br
test -f .cargo/config.toml
timeout 30m cargo test --profile gate --test mplcp_certificate --test mplcp_tableau_law --test presolve --test box_cut --test box_118 --test mplcp_guard_frac --test mplcp_chain_skip --test mplcp_sat_fast --test mplcp_rows --test mplcp_facet_pair --test mplcp_search_cut --test mplcp_undecided --test weakly_active --test duplicate_rows --test scale_tol --no-run --message-format=json 2> $W/build.err \
  | grep '"test":true' | grep '"executable":"' | sed 's/.*"executable":"\([^"]*\)".*/\1/' | sort -u > $W/executables.txt
: > $W/manifest.txt
while read -r exe; do
  b=$(basename "$exe"); cp "$exe" $W/bin/$b
  { $W/bin/$b --list --format=terse 2>/dev/null || true; } | sed -n 's/: test$//p' | while read -r t; do
    case $b in rpopt-*) case $t in boxlp::*) echo "$b $t" >> $W/manifest.txt;; esac;; *) echo "$b $t" >> $W/manifest.txt;; esac
  done
done < $W/executables.txt
cat $W/manifest.txt
