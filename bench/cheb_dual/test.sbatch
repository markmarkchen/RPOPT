#!/bin/bash
#SBATCH --job-name=cd_test
#SBATCH --dependency=singleton
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=8
#SBATCH --mem=6G
#SBATCH --time=01:00:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/chebdual/logs/%x_%j.out
# usage: sbatch test.sbatch <src-dir>   builds the touched crate's tests (gate profile, one persistent target dir, singleton) and runs
# the new unit tests plus the targeted integration tests of the code touched (single-threaded)
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
src=$1
export CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/chebdual/target_test
export CARGO_BUILD_JOBS=8
cd "$src"
find src examples tests -type f -exec touch {} +
touch Cargo.toml Cargo.lock
cargo test --profile gate --lib --test mplcp_facet_pair --test mplcp_undecided --test mplcp_certificate --test mplcp_rows --test mplcp_tableau_law --test lp_status --no-run
echo "== new unit tests"
cargo test --profile gate --lib cheb_dual -- --test-threads=1
echo "== mplcp_build lib tests"
cargo test --profile gate --lib mplcp -- --test-threads=1
for t in mplcp_facet_pair mplcp_undecided mplcp_certificate mplcp_rows mplcp_tableau_law lp_status; do
  echo "== $t"
  cargo test --profile gate --test $t -- --test-threads=1
done
