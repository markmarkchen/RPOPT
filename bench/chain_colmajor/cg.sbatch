#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J csimd_cg -o /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <manifest>; line = "<main|br> <problem> <path> <n solves>". Callgrind of solve_cg (profiling build) over the solves only,
# then per-source-line annotation of boxlp.rs (Ir, Bcm) into out/cg/<label>.<problem>.{self,lines}.txt.
set -euo pipefail
H=~/rpopt/chain-colmajor
export RAYON_NUM_THREADS=1
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
mkdir -p $H/out/cg
O=$H/out/cg/$1.$2
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=no --cache-sim=no --branch-sim=yes --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_$1 mplcp $4 $3 > $O.stdout 2> $O.valgrind.err
echo $4 > $O.nsolves
callgrind_annotate --inclusive=no --auto=no --threshold=100 $O.cg > $O.self.txt
R=/tmp/$USER-csimd-cg-$SLURM_JOB_ID; mkdir -p $R
cp -r $H/src-$1/src $R/src
sed "s#/tmp/hsuhsing-rpbuild/src/#$R/#g" $O.cg > $R/p.cg
callgrind_annotate --show=Ir,Bcm --auto=yes --context=0 --threshold=100 $R/p.cg $R/src/boxlp.rs > $O.lines.txt
rm -rf $R; gzip -f $O.cg
