#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_lpc -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: sbatch --array=0-N lpc.sbatch <manifest>   (line = "<problem path> <label>"; label main = lp_census of main, otherwise the branch with MPLCP_ROWLP=<label>)
# One task = one (problem, label): one solve with the LP census on; output out/lpc/<name>.<label>.json
set -euo pipefail
H=~/rpopt/rowlp-p1
export RAYON_NUM_THREADS=1 RPOPT_ONCE=1
read -r P L < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); mkdir -p $H/out/lpc; o=$H/out/lpc/$n.$L.json
[ -s $o ] && exit 0
if [ $L = main ]; then B=$H/bin/lp_census_main; unset MPLCP_ROWLP; else B=$H/bin/lp_census_br; export MPLCP_ROWLP=$L; fi
$B --pair $P mplcp > $o.tmp
mv $o.tmp $o
