#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:20:00 --exclude=a420 -J mp_cg -o /home/hsuhsing/rpopt/massprof/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/massprof/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <manifest>   (line = "<problem> <alg>")
# One callgrind run of the plain alg_time binary (4 reps = 5 solves + loads), then per-function inclusive and self Ir as text.
set -euo pipefail
H=~/rpopt/massprof
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/cg
O=$H/out/cg/$1.$2
[ -s $O.incl.txt ] && exit 0
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=no --cache-sim=no $H/bin/alg_time $2 4 $H/probs/$1.json > $O.stdout 2> $O.valgrind.err
callgrind_annotate --inclusive=yes --auto=no $O.cg > $O.incl.tmp
callgrind_annotate --inclusive=no --auto=no $O.cg > $O.self.txt
mv $O.incl.tmp $O.incl.txt
rm -f $O.cg
