#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_bp -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N bp.sbatch <manifest> [tag]   lines "<solver> <problem> [guard fraction]"; release build_profile (radius_split timers), 1 solve
set -euo pipefail
H=~/rpopt/masses-build
TAG=${2:-}
read -r alg problem gfrac < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/masses_build/$1)
out=$H/out/bp${TAG:+_$TAG}; mkdir -p $out
l=$alg.$problem${gfrac:+.g$gfrac}
[ -s $out/$l.json ] && exit 0
export RAYON_NUM_THREADS=1
[ -n "${gfrac:-}" ] && export RPOPT_GUARD_FRAC=$gfrac
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $out/$l.node
$H/bin/build_profile${TAG:+_$TAG} $alg 1 $H/src/bench/problems_large/$problem.json > $out/$l.json.tmp
mv $out/$l.json.tmp $out/$l.json
