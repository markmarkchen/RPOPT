#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss2_cg -o /home/hsuhsing/rpopt/ss2/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss2/logs/%x_%A_%a.err
set -euo pipefail
H=~/rpopt/ss2
read -r solver problem path < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
out=$H/out; mkdir -p $out
l=$solver.$problem
[ -s $out/$l.warm.tree ] && exit 0
export RAYON_NUM_THREADS=1
valgrind --tool=callgrind --callgrind-out-file=$out/$l.cold.cg $H/bin/flame_solve $solver $path > /dev/null 2> $out/$l.cold.vg
valgrind --tool=callgrind --toggle-collect=timed_solve --callgrind-out-file=$out/$l.warm.cg $H/bin/ss_warm $solver $path > /dev/null 2> $out/$l.warm.vg
for k in cold warm; do
  callgrind_annotate --auto=no --tree=calling --inclusive=yes --threshold=100 $out/$l.$k.cg > $out/$l.$k.tree.tmp
  callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.$k.cg > $out/$l.$k.incl
  mv $out/$l.$k.tree.tmp $out/$l.$k.tree
done
