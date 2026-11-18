#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J nbr_cg -o /home/hsuhsing/rpopt/nbr-stack/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/nbr-stack/logs/%x_%A_%a.err
# usage: [CHUNK_OFF=k] sbatch --array=0-N cg.sbatch <manifest>   (line = "<problem path> <n solves> <label main|br> [mask]")
# One callgrind run of solve_cg (profiling build, solves only), total and per-function Ir. mask: MPLCP_NBR_FAST for the branch binary (default: the built-in default).
set -euo pipefail
H=~/rpopt/nbr-stack
export RAYON_NUM_THREADS=1
read -r P N L M < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
n=$(basename $P .json); O=$H/out/cg; mkdir -p $O
T=$L${M:+_m$M}
[ -s $O/$n.$T.incl.txt ] && exit 0
[ -n "${M:-}" ] && export MPLCP_NBR_FAST=$M
valgrind --tool=callgrind --callgrind-out-file=$O/$n.$T.cg --dump-instr=no --cache-sim=no --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_$L mplcp $N $P > $O/$n.$T.stdout 2> $O/$n.$T.valgrind.err
callgrind_annotate --inclusive=yes --auto=no --threshold=100 $O/$n.$T.cg > $O/$n.$T.incl.tmp
callgrind_annotate --inclusive=no --auto=no --threshold=100 $O/$n.$T.cg > $O/$n.$T.self.txt
echo "$N" > $O/$n.$T.nsolves
mv $O/$n.$T.incl.tmp $O/$n.$T.incl.txt
rm -f $O/$n.$T.cg
