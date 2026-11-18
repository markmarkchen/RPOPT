#!/bin/bash
# usage (laptop, from ppopt_rs/): bench/sat_fast_on/rebuild_br.sh   sync the branch and submit its builds (gate region_hash + walk_scale, release alg_time + hw_profile); prints the job ids
# then, after both jobs end: ssh ... 'bash ~/rpopt/sat-fast-on/scripts/cp_br.sh <gate job> <release job>'
set -euo pipefail
./bench/sat_fast_on/sync.sh br
ssh negishi.rcac.purdue.edu 'sbatch -J sat-fast-on-build ~/rpopt/ci/build_job.sbatch ~/rpopt/sat-fast-on/src-br gate - region_hash walk_scale; sbatch -J sat-fast-on-build ~/rpopt/ci/build_job.sbatch ~/rpopt/sat-fast-on/src-br release - alg_time hw_profile'
