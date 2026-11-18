#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ld_cgall -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: MODE=plain|cache sbatch --array=0-N cg_all.sbatch <manifest>   (line = "<problem> <algorithm> <n solves>")
# One callgrind run of solve_cg_prof (profiling profile, solves only via --toggle-collect); MODE=cache adds --cache-sim=yes --branch-sim=yes.
# Output out/cgall_<mode>/<p>.<a>.{self,incl}.txt; the .cg is gzipped next to it.
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
M=${MODE:-plain}
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
O=$H/out/cgall_$M; mkdir -p $O
O=$O/$1.$2
[ -s $O.incl.txt ] && exit 0
if [ "$M" = cache ]; then SIM="--cache-sim=yes --branch-sim=yes"; SHOW="--show=Ir,Bc,Bcm,Bi,Bim,D1mr,D1mw,DLmr,DLmw"; else SIM="--cache-sim=no"; SHOW=""; fi
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=no $SIM --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_prof $2 $3 $H/probs/$1.json > $O.stdout 2> $O.valgrind.err
callgrind_annotate $SHOW --inclusive=yes --auto=no --threshold=100 $O.cg > $O.incl.tmp
callgrind_annotate $SHOW --inclusive=no --auto=no --threshold=100 $O.cg > $O.self.txt
echo "$3" > $O.nsolves
mv $O.incl.tmp $O.incl.txt
gzip -f $O.cg
