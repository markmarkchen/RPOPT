#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -J ld_tree -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N tree.sbatch <manifest man_cg.txt>   (line = "<problem> <algorithm> <n>")
# Caller tree (callgrind_annotate --tree=caller) of the plain callgrind profile out/cg/<p>.<a>.cg.gz, for the allocation sites (bench/alloc_cut/sites.py).
set -euo pipefail
H=~/rpopt/loser-reprofile
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/tree
O=$H/out/tree/$1.$2
[ -s $O.tree.txt ] && exit 0
zcat $H/out/cg/$1.$2.cg.gz > $O.cg
cp $H/out/cg/$1.$2.self.txt $O.self.txt
cp $H/out/cg/$1.$2.nsolves $O.nsolves
callgrind_annotate --tree=caller --inclusive=yes --auto=no --threshold=100 $O.cg > $O.tree.tmp
mv $O.tree.tmp $O.tree.txt
rm -f $O.cg
