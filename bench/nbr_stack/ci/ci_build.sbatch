#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:40:00 --exclude=a420 -J nbrci-tests-build -o /home/hsuhsing/rpopt/nbr-stack/ci/logs/%x_%j.out -e /home/hsuhsing/rpopt/nbr-stack/ci/logs/%x_%j.err
# Full CI, step 1: every test binary of ~/rpopt/nbr-stack/ci/src (gate profile, default features) in a private node-local target dir
# (ci_build.sh uses a shared Lustre target dir that stalls), the lp_census feature check, and the manifest "<binary> <test name>".
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-nbrcit-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
W=~/rpopt/nbr-stack/ci/tests; rm -rf $W; mkdir -p $W/bin $W/out
cd ~/rpopt/nbr-stack/ci/src
test -f .cargo/config.toml
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
timeout 30m cargo test --profile gate --no-run --message-format=json 2> $W/build.err \
  | grep '"test":true' | grep '"executable":"' | sed 's/.*"executable":"\([^"]*\)".*/\1/' | sort -u > $W/executables.txt
: > $W/manifest.txt
while read -r exe; do
  b=$(basename "$exe"); cp "$exe" $W/bin/$b
  { $W/bin/$b --list --format=terse 2>/dev/null || true; } | sed -n 's/: test$//p' | while read -r t; do echo "$b $t" >> $W/manifest.txt; done
done < $W/executables.txt
echo "binaries $(wc -l < $W/executables.txt) tests $(wc -l < $W/manifest.txt)"
if timeout 20m cargo check --profile gate --features lp_census --examples > $W/census_check.txt 2>&1; then echo "census feature check ok"; else echo "CENSUS FEATURE BUILD FAILED"; fi
