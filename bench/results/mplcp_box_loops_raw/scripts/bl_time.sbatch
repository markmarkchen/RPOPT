#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# paired full-solve timing. usage: sbatch -J bl_time --array=0-N --export=ALL,MAN=time_man.txt,OUTD=time bl_time.sbatch
# manifest line: "<name> <problem path> <alternation> <reps>". One task: binaries main0, fin and main0b (the same binary again: A/A) run `reps` times each,
# interleaved, the order shuffled within every round; solve_s of region_hash mplcp (solve only) is recorded per run with the node and its load.
set -euo pipefail
D=/scratch/negishi/hsuhsing/boxloops
read name path alt reps < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/$MAN)
export RAYON_NUM_THREADS=1
mkdir -p $D/out/$OUTD
o=$D/out/$OUTD/$name.$alt
[ -s $o.time ] && exit 0
{
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
for r in $(seq 1 $reps); do
  for b in $(printf '%s\n' main0 fin main0b | shuf); do
    s=$($D/bin/$b/region_hash mplcp $path | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$b $r $s"
  done
done
} > $o.tmp
mv $o.tmp $o.time
