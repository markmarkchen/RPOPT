#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:20:00 --exclude=a420 -J td_cg -o /home/hsuhsing/rpopt/thin-diag/logs/%x_%j.out -e /home/hsuhsing/rpopt/thin-diag/logs/%x_%j.err
# Callgrind of plain alg_time mplcp on masses3_N2 (4 reps), collecting only inside build_cand (--toggle-collect), exclusive Ir per function.
set -euo pipefail
H=~/rpopt/thin-diag
export RAYON_NUM_THREADS=1
mkdir -p $H/out/cg $H/probs
cp -n ~/rpopt/massprof/probs/masses3_N2.json $H/probs/
O=$H/out/cg/masses3_N2.build
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=no --cache-sim=no --toggle-collect='*build_cand*' ~/rpopt/massprof/bin/alg_time mplcp 4 $H/probs/masses3_N2.json > $O.stdout 2> $O.valgrind.err
callgrind_annotate --inclusive=no --auto=no $O.cg > $O.self.txt
callgrind_annotate --inclusive=yes --auto=no $O.cg > $O.incl.txt
rm -f $O.cg
