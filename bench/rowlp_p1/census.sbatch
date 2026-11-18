#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:15:00 --exclude=a420 -J rl_census -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: sbatch --array=0-17 census.sbatch <manifest>   (line = "<problem file>"); binary ~/rpopt/rowlp-p1/bin/rowlp_census (feature rowlp_census)
# One task = one problem: one solve with the shadow census on; output out/census/<problem>.json (one line).
set -euo pipefail
H=~/rpopt/rowlp-p1
export RAYON_NUM_THREADS=1
f=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $f .json)
mkdir -p $H/out/census
o=$H/out/census/$n.json
[ -s $o ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $o.node
$H/bin/rowlp_census mplcp $f > $o.tmp
mv $o.tmp $o
