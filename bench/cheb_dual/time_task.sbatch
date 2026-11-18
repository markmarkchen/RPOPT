#!/bin/bash
#SBATCH --job-name=cd_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:40:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/chebdual/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <manifest "name path alt kind reps"> <outdir>
# kind: AB = main vs branch, AA = main vs main#2 (long problems, one pair per task, reps solves of each binary);
#       TRI = main, main#2 and branch in one task (short problems, reps solves of each).
# All runs of a task are shuffled on one node; writes <label> <solve_s> per run, the node and its load.
set -euo pipefail
B=$HOME/rpopt/chebdual/bins
out=$2
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
set -- $line
name=$1; path=$2; alt=$3; kind=$4; reps=$5
res="$out/$name.$alt.$kind.time"
[ -s "$res" ] && exit 0
case $kind in AB) labels="main branch" ;; AA) labels="main main2" ;; TRI) labels="main main2 branch" ;; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(for x in $labels; do for r in $(seq $reps); do echo $x; done; done | shuf); do
    case $b in branch) bin=$B/${NEW:-new}/region_hash ;; main2) bin=$B/main/region_hash ;; *) bin=$B/main/region_hash ;; esac
    s=$("$bin" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$b $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
