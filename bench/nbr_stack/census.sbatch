#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J nbr_census -o /home/hsuhsing/rpopt/nbr-stack/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/nbr-stack/logs/%x_%A_%a.err
# usage: sbatch --array=0-N census.sbatch <manifest>   (line = "<problem path> <label main|main2|br>")
# lp_census (feature lp_census, release) of one problem, one solve: the counters are deterministic, so main against main2 (a rerun) names the noisy ones.
set -euo pipefail
H=~/rpopt/nbr-stack
export RAYON_NUM_THREADS=1 RPOPT_ONCE=1
read -r P L < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); O=$H/out/census; mkdir -p $O
[ -s $O/$n.$L.json ] && exit 0
b=$L; case $L in main2|main3|main4) b=main;; br2|br3) b=br;; esac
$H/bin/lp_census_$b --pair $P mplcp > $O/$n.$L.tmp
mv $O/$n.$L.tmp $O/$n.$L.json
