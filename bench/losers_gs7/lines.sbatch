#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -J ld_lines -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N lines.sbatch <manifest>   (line = "<problem> <algorithm>")
# Per-source-line annotation of one cache-simulated callgrind profile (out/cgc/<p>.<a>.cg.gz) for the mplcp source files; output out/lines/<p>.<a>.txt.
# The build ran at /tmp/hsuhsing-rpbuild/src (the crate root): a symlink to the synced sources makes the annotator find them.
set -euo pipefail
H=~/rpopt/loser-reprofile
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/lines
O=$H/out/lines/$1.$2.txt
[ -s $O ] && exit 0
R=/tmp/$USER-ld-lines-$SLURM_JOB_ID
mkdir -p $R/src
cp -r $H/src/ppopt_rs/src/. $R/src/
zcat $H/out/cgc/$1.$2.cg.gz | sed "s#/tmp/hsuhsing-rpbuild/src/#$R/#g" > $R/p.cg
S=$R/src
callgrind_annotate --show=Ir,Bcm,D1mr --auto=yes --context=0 --threshold=100 $R/p.cg $S/algorithms/mplcp.rs $S/algorithms/mplcp_build.rs $S/boxlp.rs $S/mpqp_utils.rs > $O.tmp
mv $O.tmp $O
rm -rf $R
