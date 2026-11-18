#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ac_test -o /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.err
# usage: sbatch --array=0-N tests_task.sbatch   one test per task (as ci_test.sh): <binary> --exact <name> --test-threads=1, run from the source tree
set -euo pipefail
W=~/rpopt/chain-colmajor/tests
read -r bin name < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/manifest.txt)
cd ~/rpopt/chain-colmajor/src-br
EXTRA=${EXTRA:-}
rc=0
$W/bin/$bin --exact "$name" --test-threads=1 $EXTRA > $W/out/${TAG:-}$SLURM_ARRAY_TASK_ID.log 2>&1 || rc=$?
r=$(grep -E "^test result" $W/out/${TAG:-}$SLURM_ARRAY_TASK_ID.log | tail -1 || true)
echo "$bin $name rc=$rc :: $r" > $W/out/${TAG:-}$SLURM_ARRAY_TASK_ID.txt
