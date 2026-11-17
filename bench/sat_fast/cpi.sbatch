#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sf_cpi -o /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cpi.sbatch <binary suffix> <manifest>; manifest line "problem dep reps rounds"; task = line (index / 5) + 1, alternation = index % 5
# slots: mplcp (off), mplcp+sf, mplcp (off, the A/A partner of slot 0); blocks rotate per round inside the task (ss_cpi)
set -euo pipefail
H=~/rpopt/sf
S=$1
read -r problem dep reps rounds < <(sed -n "$((SLURM_ARRAY_TASK_ID / 5 + 1))p" $2)
alt=$((SLURM_ARRAY_TASK_ID % 5))
out=$H/out/cpi_$S; mkdir -p $out
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $out/$problem.dep$dep.$alt.node
[ -s $out/$problem.dep$dep.$alt.txt ] && exit 0
RPOPT_DEP_ROWS=$dep RAYON_NUM_THREADS=1 $H/bin/ss_cpi_$S $H/src/bench/problems_large/$problem.json $reps $rounds mplcp mplcp+sf mplcp > $out/$problem.dep$dep.$alt.txt.tmp
mv $out/$problem.dep$dep.$alt.txt.tmp $out/$problem.dep$dep.$alt.txt
