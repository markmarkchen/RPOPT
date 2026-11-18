#!/bin/bash
#SBATCH --job-name=cd_hw
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:30:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/chebdual/logs/%x_%A_%a.out
# usage: sbatch --array=0-N hw_task.sbatch <manifest "name path alt"> <outdir>
# hw_profile (cycles, instructions, ...) of main and branch, one solve each (plus the harness's warm-up), shuffled on one node
set -euo pipefail
B=$HOME/rpopt/chebdual/bins
out=$2
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
set -- $line
name=$1; path=$2; alt=$3
res="$out/$name.$alt.hw"
[ -s "$res" ] && exit 0
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf 'main\nnew\n' | shuf); do
    d=$b; [ "$b" = new ] && d=${NEW:-new}
    echo "$b $("$B/$d/hw_profile" mplcp 1 "$path")"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
