#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J bl_cg -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# full-solve callgrind with branch simulation. manifest cg_man.txt: "<tag> <name> <path>"
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/boxloops
read tag name path < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/cg_man.txt)
export RAYON_NUM_THREADS=1
mkdir -p $D/out/cgfull
o=$D/out/cgfull/$tag.$name
[ -s $o.sum ] && exit 0
timeout 540 valgrind --tool=callgrind --branch-sim=yes --callgrind-out-file=$o.cg $D/bin/$tag/flame_solve mplcp $path > $o.stdout 2> $o.vg
grep -m1 '^summary' $o.cg > $o.sum
callgrind_annotate $o.cg 2>/dev/null | sed -n 1,60p > $o.annot
