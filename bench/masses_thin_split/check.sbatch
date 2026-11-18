#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J masses-thin-split-qp -o /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.err
# usage: sbatch --array=0-N check.sbatch <manifest>   (line = "<problem> <set file name> <algorithm whose solution the sets are checked against>")
# thin_check mode c (bench thin-check tooling): solve with the algorithm, then for every listed set the builder radius, the QP at the Chebyshev centre,
# and the regions of that solution containing the centre. Output out/qp/<problem>.<name>.jsonl.
set -euo pipefail
H=~/rpopt/masses-thin-split
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/qp/work
[ -s $H/out/qp/$1.$2.jsonl ] && exit 0
W=$H/out/qp/work/$1.$2; mkdir -p $W
$H/bin/thin_check c $H/probs/$1.json $3 $W $H/out/sets/$1.$2.txt
cp $W/$1.jsonl $H/out/qp/$1.$2.jsonl.tmp
mv $H/out/qp/$1.$2.jsonl.tmp $H/out/qp/$1.$2.jsonl
