#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_hw -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: sbatch --array=0-N hw.sbatch <manifest>   (line = "<problem path> <reps> <label>"); hw_profile mplcp: cycles, instructions, branches, L1d, cache per solve
# label main = hw_profile of main, otherwise the branch with MPLCP_ROWLP=<label>. Output out/hw/<name>.<label>.json
set -euo pipefail
H=~/rpopt/rowlp-p1
export RAYON_NUM_THREADS=1
read -r P R L < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); mkdir -p $H/out/hw; o=$H/out/hw/$n.$L.json
[ -s $o ] && exit 0
if [ $L = main ]; then B=$H/bin/hw_profile_main; unset MPLCP_ROWLP; else B=$H/bin/hw_profile_br; export MPLCP_ROWLP=$L; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $o.node
$B mplcp $R $P > $o.tmp
mv $o.tmp $o
