#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:30 --exclude=a420 -J ld_cgc -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <manifest>   (line = "<problem> <algorithm> <n solves>")
# One callgrind run of solve_cg (the solves only: --toggle-collect), then the exclusive and inclusive per-function Ir as text, all functions (threshold 100).
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/cgc
O=$H/out/cgc/$1.$2
[ -s $O.incl.txt ] && exit 0
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=no --cache-sim=yes --branch-sim=yes --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_prof $2 $3 $H/probs/$1.json > $O.stdout 2> $O.valgrind.err
callgrind_annotate --show=Ir,Bc,Bcm,Bi,Bim,D1mr,D1mw,DLmr,DLmw --inclusive=yes --auto=no --threshold=100 $O.cg > $O.incl.tmp
callgrind_annotate --show=Ir,Bc,Bcm,Bi,Bim,D1mr,D1mw,DLmr,DLmw --inclusive=no --auto=no --threshold=100 $O.cg > $O.self.txt
echo "$3" > $O.nsolves
mv $O.incl.tmp $O.incl.txt
gzip -f $O.cg
