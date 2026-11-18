#!/bin/bash
# usage (on Negishi login node, submits only): bash ~/rpopt/sat-fast-on/scripts/build.sh
# four private 8-CPU build jobs (own job name, no singleton): gate region_hash + walk_scale and release alg_time + hw_profile, for main and for the branch.
# Each job prints the cached binary paths; cp_bins.sh copies them to ~/rpopt/sat-fast-on/bin/<name>_<main|br>.
set -euo pipefail
H=~/rpopt/sat-fast-on
for v in main br; do
  sbatch -J sat-fast-on-build ~/rpopt/ci/build_job.sbatch $H/src-$v gate - region_hash walk_scale
  sbatch -J sat-fast-on-build ~/rpopt/ci/build_job.sbatch $H/src-$v release - alg_time hw_profile
done
