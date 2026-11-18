#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ld_deg -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N deg_all.sbatch <manifest>   (line = "<problem> <algorithm> <reps>")
# One degen_profile run (feature degen_profile: class shares and sub-phase timers; 1 warm-up solve + <reps> instrumented solves), pinned.
# Output out/deg/<problem>.<algorithm>.txt (node, load, json).
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/deg
OUT=$H/out/deg/$1.$2.txt
[ -s $OUT ] && exit 0
CPU=$(taskset -pc $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
TMP=$OUT.tmp
{ echo -e "node\t$(hostname -s)\tcpu\t$CPU\tload0\t$(cut -d' ' -f1 /proc/loadavg)"; echo -e "deg\t$(taskset -c $CPU $H/bin/degen_profile $2 $3 $H/probs/$1.json)"; echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)"; } > $TMP
mv $TMP $OUT
