#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# paired replay timing. usage: sbatch -J bl_pair --array=0-N --export=ALL,BINS="base2 s3 new1 base2",MAN=pair_man.txt bl_pair.sbatch
# manifest line: "<dump basename> <alternation>". One task = one (dump, alternation): every binary replays the dump once (--reps 3, bit check), in a shuffled
# order; the same tag may appear twice (A/A). Output: out/pair/<dump>.<alt>.<position>_<tag>.txt
set -euo pipefail
D=/scratch/negishi/hsuhsing/boxloops
read f alt < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/$MAN)
export RAYON_NUM_THREADS=1
OUTD=${OUTD:-pair}
mkdir -p $D/out/$OUTD
F=$D/dump/$f.kd; [ -s $F ] || F=/scratch/negishi/hsuhsing/buildan_b/dump/$f.kd
o=$D/out/$OUTD/$f.$alt
[ -s $o.done ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $o.node
# shuffled order, seed = alternation and array index
i=0
for t in $(echo $BINS | tr ' ' '\n' | awk -v s=$((alt*7919+SLURM_ARRAY_TASK_ID)) 'BEGIN{srand(s)}{print rand(), $0}' | sort -n | cut -d' ' -f2); do
  i=$((i+1))
  timeout 300 $D/bin/$t/kernel_replay $F --reps 3 > $o.$i\_$t.tmp
  mv $o.$i\_$t.tmp $o.$i\_$t.txt
done
touch $o.done
