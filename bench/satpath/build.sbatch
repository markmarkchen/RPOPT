#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 -J sp_build--exclude=a420 -o /home/hsuhsing/rpopt/sp/logs/%x_%j.out -e /home/hsuhsing/rpopt/sp/logs/%x_%j.err
# gate-profile binaries (region_hash, walk_scale), release binaries (alg_time, ss_warm, gen_sat) of ~/rpopt/sp/src; MPLCP_SATPATH switches the change, so one binary serves both sides
set -euo pipefail
export CC=gcc CXX=g++ CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR=/tmp/$USER-sp-$SLURM_JOB_ID
trap "rm -rf $CARGO_TARGET_DIR" EXIT
cd ~/rpopt/sp/${SRC:-src}
find . -type f \( -name "*.rs" -o -name Cargo.toml -o -name Cargo.lock \) -exec touch {} +
T=$CARGO_TARGET_DIR
S=${1:-sp}
timeout 20m cargo build --profile gate --example region_hash --example walk_scale --example scale_variants 2>&1 | tail -1
cp $T/gate/examples/scale_variants ~/rpopt/sp/bin/scale_variants_$S
cp $T/gate/examples/region_hash ~/rpopt/sp/bin/region_hash_$S
cp $T/gate/examples/walk_scale ~/rpopt/sp/bin/walk_scale_$S
timeout 20m cargo build --release --example alg_time --example ss_warm --example gen_sat --example sat_cost 2>&1 | tail -1
for e in alg_time ss_warm gen_sat sat_cost; do cp $T/release/examples/$e ~/rpopt/sp/bin/${e}_$S; done
md5sum ~/rpopt/sp/bin/*_$S
