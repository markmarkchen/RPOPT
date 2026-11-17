#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J gd_gate -o /home/hsuhsing/rpopt/guard-default/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/guard-default/logs/%x_%A_%a.err
# usage: sbatch --array=0-N gate.sbatch <manifest>   manifest line: "<setting> <algorithm> <problem> <env, ';'-separated, or ->"
# One serial solve per task (gate-profile region_hash); writes out/gate/<setting>/<problem>.{sets,out}: sorted active sets and the region_hash line.
set -euo pipefail
H=~/rpopt/guard-default
read -r set alg name env < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/guard_default/$1)
d=$H/out/gate/$set; mkdir -p $d
[ -s $d/$name.out ] && exit 0
export RAYON_NUM_THREADS=1
if [ "$env" != - ]; then for kv in ${env//;/ }; do export "$kv"; done; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$name.node
RPOPT_SETS_OUT=$d/$name.sets $H/bin/region_hash_gate $alg $H/src/bench/problems_large/$name.json > $d/$name.out.tmp 2> $d/$name.err
mv $d/$name.out.tmp $d/$name.out
