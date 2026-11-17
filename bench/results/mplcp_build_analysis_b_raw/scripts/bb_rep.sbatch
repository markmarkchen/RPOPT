#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:08:00 --exclude=a420 -o /scratch/negishi/hsuhsing/buildan_b/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/buildan_b/logs/%x_%A_%a.err
# array over replaylist.txt lines: "<file basename> <mode>"; mode: time (all records, reps 3, hw counters) or cg300 (callgrind, 300 records, 1 rep) or cg0 (callgrind baseline, 0 records)
set -euo pipefail
D=/scratch/negishi/hsuhsing/buildan_b
read f mode < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/replaylist.txt)
export RAYON_NUM_THREADS=1
mkdir -p $D/rep
o=$D/rep/$f.$mode.txt
[ -s $o ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $o.tmp
case $mode in
 time) timeout 420 $D/bin/kernel_replay $D/dump/$f.kd --reps 3 --hw --times $D/rep/$f.times.tsv >> $o.tmp;;
 tab) timeout 420 $D/bin/kernel_replay $D/dump/$f.kd --reps 3 --hw --tableau-only >> $o.tmp;;
 cg) timeout 420 valgrind --tool=callgrind --callgrind-out-file=/dev/null $D/bin/kernel_replay $D/dump/$f.kd --limit 300 --cg >> $o.tmp 2>&1;;
 cgp) timeout 420 valgrind --tool=callgrind --callgrind-out-file=/dev/null $D/bin/kernel_replay $D/dump/$f.kd --limit 300 --parse-only >> $o.tmp 2>&1;;
esac
mv $o.tmp $o
