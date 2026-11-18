#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J masses-thin-split-qp2 -o /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.err
# usage: sbatch --array=0-N check2.sbatch <manifest>   (line = "<problem> <set file name> <algorithm A> <algorithm B>")
# thin_check mode d: the sets are regions of A; QP at the Chebyshev centre of A's own region, coverage of that centre by B's regions. Output out/qp2/<problem>.<name>.jsonl.
set -euo pipefail
H=~/rpopt/masses-thin-split
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/qp2/work
[ -s $H/out/qp2/$1.$2.jsonl ] && exit 0
W=$H/out/qp2/work/$1.$2; mkdir -p $W
$H/bin/thin_check2 d $H/probs/$1.json $3 $4 $W $H/out/sets/$1.$2.txt
cp $W/$1.jsonl $H/out/qp2/$1.$2.jsonl.tmp
mv $H/out/qp2/$1.$2.jsonl.tmp $H/out/qp2/$1.$2.jsonl
