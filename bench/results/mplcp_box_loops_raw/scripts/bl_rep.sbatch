#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# usage: sbatch -J bl_rep --array=0-N --export=ALL,TAG=base,MAN=rep_man.txt bl_rep.sbatch
# manifest line: "<dump basename> <mode>"; mode: t (time, 3 reps, all records, bit check) | h0 h1 h2 (--hw-set) | cg (callgrind, 300 records, branch+cache sim)
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/boxloops
read f mode < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/$MAN)
export RAYON_NUM_THREADS=1
mkdir -p $D/out/$TAG
o=$D/out/$TAG/$f.$mode
[ -s $o.txt ] && exit 0
K=$D/bin/$TAG/kernel_replay
F=$D/dump/$f.kd; [ -s $F ] || F=/scratch/negishi/hsuhsing/buildan_b/dump/$f.kd
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $o.tmp
case $mode in
 t) timeout 420 $K $F --reps 3 --times $o.times.tsv >> $o.tmp;;
 h0|h1|h2) timeout 420 $K $F --reps 1 --hw --hw-set ${mode#h} >> $o.tmp;;
 cg) timeout 420 valgrind --tool=callgrind --branch-sim=yes --cache-sim=yes --callgrind-out-file=$o.cg $K $F --limit 300 --cg >> $o.tmp 2>&1
     callgrind_annotate $o.cg > $o.annot.txt 2>&1 || true;;
esac
mv $o.tmp $o.txt
