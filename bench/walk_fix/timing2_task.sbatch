#!/bin/bash
#SBATCH --job-name=wf_timing2
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N timing2_task.sbatch <release-bins-dir-name> <manifest> <outdir> "<mask list>"
# manifest lines: "<problem> <alternation>". One task = one (problem, alternation): the same binary solves the problem once per mask in the
# list (a mask = bits of the walk fixes switched off; 0 twice gives the A/A pair), in shuffled order on one node.
set -euo pipefail
bin=$HOME/rpopt/walk-fix/bins/$1/region_hash
out=$3
masks=$4
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$2")
set -- $line
prob=$1
alt=$2
res="$out/$prob.$alt.time"
[ -s "$res" ] && exit 0
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for m in $(for x in $masks; do echo $x; done | shuf); do
    s=$(RPOPT_FIX_OFF=$m "$bin" mplcp "$HOME/rpopt/walk-fix/probs/$prob.json" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$m $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
