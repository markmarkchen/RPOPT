#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ba_cg -o /scratch/negishi/hsuhsing/buildan/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/buildan/logs/%x_%A_%a.err
set -euo pipefail
D=/scratch/negishi/hsuhsing/buildan
i=$SLURM_ARRAY_TASK_ID; side=$((i%2)); li=$((i/2))
P=(pop_054 pop_073 pop_021); n=${P[$li]}
w=combinatorial_graph; [ $side = 0 ] && alg=mplcp || alg=$w
RAYON_NUM_THREADS=1 valgrind --tool=cachegrind --cache-sim=yes --branch-sim=yes --I1=32768,8,64 --D1=32768,8,64 --LL=524288,8,64 --cachegrind-out-file=$D/out/cg_${n}_$alg.out $D/bin/flame_solve $alg $D/src/bench/problems_large/$n.json 2> $D/out/cg_${n}_$alg.txt
