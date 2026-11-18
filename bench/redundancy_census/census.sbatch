#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rc_census -o /home/hsuhsing/rpopt/redundancy-census/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/redundancy-census/logs/%x_%A_%a.err
# usage: BIN=<dup_census binary> sbatch --array=0-56 census.sbatch <manifest>   (line = "<problem> <path under src/> <plain|noplain> <group>")
# One task = one problem = one counted solve (plus one uncounted plain solve first unless noplain). Output out/census/<problem>.json (node, load, json line).
set -euo pipefail
H=/home/hsuhsing/rpopt/redundancy-census
export RAYON_NUM_THREADS=1
read -r name path mode grp < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
mkdir -p $H/out/census
OUT=$H/out/census/$name.json
[ -s $OUT ] && exit 0
{ echo -e "node\t$(hostname -s)\tload0\t$(cut -d' ' -f1 /proc/loadavg)\tgroup\t$grp"; echo -e "census\t$($BIN $H/src/$path $mode)"; echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)"; } > $OUT.tmp
mv $OUT.tmp $OUT
