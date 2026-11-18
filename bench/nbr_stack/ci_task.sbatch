#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:40:00 --exclude=a420 -J nbrci_test -o /home/hsuhsing/rpopt/nbr-stack/ci/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/nbr-stack/ci/logs/%x_%A_%a.err
# one test per task: <binary> --exact <name> --test-threads=1, run from the source tree (usage: sbatch --array=0-N tests_task.sbatch)
set -euo pipefail
W=~/rpopt/nbr-stack/ci/tests
read -r bin name < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/manifest.txt)
cd ~/rpopt/nbr-stack/ci/src
rc=0
$W/bin/$bin --exact "$name" --test-threads=1 > $W/out/$SLURM_ARRAY_TASK_ID.log 2>&1 || rc=$?
r=$(grep -E "^test result" $W/out/$SLURM_ARRAY_TASK_ID.log | tail -1 || true)
echo "$bin $name rc=$rc :: $r" > $W/out/$SLURM_ARRAY_TASK_ID.txt
