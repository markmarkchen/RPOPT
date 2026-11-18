#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J hk_cg -o /home/hsuhsing/rpopt/hotkernel-census/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/hotkernel-census/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <manifest>   (line = "<problem> <n solves>")
# One callgrind run of mplcp's solve_cg (profiling build; --toggle-collect on run_solve = the solves only) with per-instruction costs
# (--dump-instr=yes), branch simulation (Bc, Bcm per instruction) and jump counts (--collect-jumps). Output: out/cg/<problem>.cg.gz
set -euo pipefail
H=~/rpopt/hotkernel-census
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/cg
O=$H/out/cg/$1
[ -s $O.cg.gz ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=yes --compress-pos=no --compress-strings=no --collect-jumps=yes --branch-sim=yes --cache-sim=no --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_prof mplcp $2 $H/probs/$1.json > $O.stdout 2> $O.valgrind.err
echo "$2" > $O.nsolves
gzip -f $O.cg
