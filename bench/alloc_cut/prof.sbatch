#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ac_prof -o /home/hsuhsing/rpopt/alloc-cut/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/alloc-cut/logs/%x_%A_%a.err
# usage: [TAG=main|br] sbatch --array=0-N prof.sbatch <manifest>   (line = "<problem json path> <n solves>")
# One task = one problem: alloc_profile (System allocator counted, 1 solve) and one callgrind run of solve_cg (solves only, --toggle-collect),
# with the exclusive, inclusive and caller-tree text. Binaries bin/prof_<TAG>_{solve_cg,alloc_profile} (profiling profile: line tables).
set -euo pipefail
H=~/rpopt/alloc-cut; T=${TAG:-main}
export RAYON_NUM_THREADS=1
read -r P N < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); O=$H/out/prof_$T; mkdir -p $O
[ -s $O/$n.tree.txt ] && exit 0
$H/bin/prof_${T}_alloc_profile mplcp $P > $O/$n.alloc.json
valgrind --tool=callgrind --callgrind-out-file=$O/$n.cg --dump-instr=no --cache-sim=no --toggle-collect=solve_cg::run_solve $H/bin/prof_${T}_solve_cg mplcp $N $P > $O/$n.stdout 2> $O/$n.valgrind.err
callgrind_annotate --inclusive=yes --auto=no --threshold=100 $O/$n.cg > $O/$n.incl.txt
callgrind_annotate --inclusive=no --auto=no --threshold=100 $O/$n.cg > $O/$n.self.txt
callgrind_annotate --tree=caller --inclusive=yes --auto=no --threshold=100 $O/$n.cg > $O/$n.tree.tmp
echo "$N" > $O/$n.nsolves
mv $O/$n.tree.tmp $O/$n.tree.txt
rm -f $O/$n.cg
