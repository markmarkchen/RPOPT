#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J te_task -o /home/hsuhsing/rpopt/thin-exits/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/thin-exits/logs/%x_%A_%a.err
# usage: sbatch --array=0-2 exits_task.sbatch <manifest> <degen_profile binary>   (manifest line = "<problem> <alt> <reps>")
# One task = one problem: degen_profile mplcp with the exit counters (gate profile, counts only), one repetition plus the per-region log solve.
# Output out/prof/<problem>.<alt>.txt (JSON line), log out/log/<problem>.<alt>.mplcp.log.
set -euo pipefail
H=~/rpopt/thin-exits
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
BIN=$2
set -- $line
P=$H/probs/$1.json; ALT=$2; REPS=$3
OUT=$H/out/prof/$1.$ALT.txt
[ -s $OUT ] && exit 0
CPU=$(taskset -cp $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
export DEGPROF_REGLOG=$H/out/log/$1.$ALT.mplcp.log
r=$(taskset -c $CPU $BIN mplcp $REPS $P)
echo -e "node\t$(hostname -s)\treps\t$REPS\n$r" > $OUT.tmp
mv $OUT.tmp $OUT
