#!/bin/bash
#SBATCH --job-name=tpf_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <manifest "name path alt mode reps"> <outdir>   (absolute paths)
# One task = one (problem, alternation, comparison pair): release region_hash of main and of tol (mode AB) or main twice (mode AA), `reps` solves each,
# order shuffled, on one node. Writes solve_s per run, the node and its load. The tol binary runs at the defaults (RPOPT_TOL unset).
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
out=$2
mkdir -p "$out"
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
name=$1; path=$2; alt=$3; mode=$4; reps=$5
res="$out/$name.$alt.$mode.time"
[ -s "$res" ] && exit 0
case $mode in AB) runs="tol main" ;; AA) runs="main main2" ;; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for r in $(for x in $runs; do for i in $(seq $reps); do echo "$x"; done; done | shuf); do
    b=${r%2}
    s=$(RAYON_NUM_THREADS=1 "$W/bin/$b/release/region_hash" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$r $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
