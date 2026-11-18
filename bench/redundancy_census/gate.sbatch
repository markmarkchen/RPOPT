#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rc_gate -o /home/hsuhsing/rpopt/redundancy-census/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/redundancy-census/logs/%x_%A_%a.err
# usage: [CHUNK_OFF=k] BIN_base=.. BIN_off=.. BIN_on=.. sbatch --array=0-N gate.sbatch <manifest>   (line = "hash <label> <name> <problem path>", label base|off|on)
# base: region_hash of main 2c238728; off: region_hash of this tree, feature off; on: region_hash of this tree with feature dup_census (counters on).
# writes out/gate/hash_<label>/<name>.{sets,out,err,node}
set -euo pipefail
H=/home/hsuhsing/rpopt/redundancy-census
read -r kind lab name arg < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
d=$H/out/gate/${kind}_$lab; mkdir -p $d
[ -s $d/$name.out ] && exit 0
export RAYON_NUM_THREADS=1
B=BIN_$lab; B=${!B}
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$name.node
RPOPT_SETS_OUT=$d/$name.sets $B mplcp $arg > $d/$name.out.tmp 2> $d/$name.err
mv $d/$name.out.tmp $d/$name.out
