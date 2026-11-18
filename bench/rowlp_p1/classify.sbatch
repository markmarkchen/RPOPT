#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_cls -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: [ROWLP_REF_ALGS=graph,combinatorial] sbatch --export=ALL --array=0-N classify.sbatch <manifest> <outdir name>
# manifest line: "<problem file> <variant> <setting> <tag>"; one task = one (program, variant, setting): rowlp_classify solves at setting 0 and at the setting (and the reference solvers), writes out/<outdir>/<tag>.jsonl
set -euo pipefail
H=~/rpopt/rowlp-p1
export RAYON_NUM_THREADS=1
read -r P V S T < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
d=$H/out/$2; mkdir -p $d
[ -s $d/$T.summary ] && exit 0
echo "node $(hostname -s)" > $d/$T.node
$H/bin/rowlp_classify $P $V $S $d/$T.jsonl > $d/$T.summary.tmp
mv $d/$T.summary.tmp $d/$T.summary
