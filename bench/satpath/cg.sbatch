#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sp_cg -o /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <suffix> <manifest>; manifest line: <problem path> <mode>
# callgrind of one warm solve (ss_warm: only timed_solve is collected); out/cg_<suffix>/<name>.m<mode>.{cg,incl,out,vg}
set -euo pipefail
H=~/rpopt/sp
S=$1
read -r f mode < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $2)
name=$(basename $f .json)
out=$H/out/cg_$S; mkdir -p $out
l=$name.m$mode
[ -s $out/$l.incl ] && exit 0
export RAYON_NUM_THREADS=1 MPLCP_SATPATH=$mode
valgrind --tool=callgrind --toggle-collect=timed_solve --callgrind-out-file=$out/$l.cg $H/bin/ss_warm_$S mplcp $f > $out/$l.out 2> $out/$l.vg
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.cg > $out/$l.incl.tmp
mv $out/$l.incl.tmp $out/$l.incl
