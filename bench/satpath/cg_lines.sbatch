#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sp_cgl -o /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.err
# usage: sbatch --array=0-2 cg_lines.sbatch ; one callgrind run per problem of the OFF path (satpath absent from the binary)
# binary: ~/rpopt/degprof/bin/alg_time (sources of 93f25bfb, release with line tables); keeps the .cg for ceiling.py (line-level self and call-site inclusive costs)
set -euo pipefail
P=(pop_014 pop_009 pop_021)
p=${P[$SLURM_ARRAY_TASK_ID]}
O=~/rpopt/sp/out/cg_lines; mkdir -p $O
[ -s $O/$p.cg ] && exit 0
export RAYON_NUM_THREADS=1
valgrind --tool=callgrind --callgrind-out-file=$O/$p.cg.tmp --dump-instr=no --cache-sim=no ~/rpopt/degprof/bin/alg_time mplcp 4 ~/rpopt/degprof/probs/$p.json > $O/$p.stdout 2> $O/$p.vg
mv $O/$p.cg.tmp $O/$p.cg
