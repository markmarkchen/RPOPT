#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:40:00 -J bp_prof -o /home/hsuhsing/rpopt/buildprof/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/buildprof/logs/%x_%A_%a.err
set -euo pipefail
R=~/rpopt/buildprof
read n alg < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $R/list.txt)
B=~/rpopt/bincache/src-b5dde0d26e90-lock-049f3bfd-ex-067dbd9c7c65/release/build_profile
PL=~/rpopt/bincache/src-ddcfeff6768d-lock-049f3bfd-ex-st3A/release/alg_time
P=$R/prob/$n.json
o=$R/out/${n}__${alg}.jsonl; mkdir -p $R/out
[ -s $o ] && { echo skip; exit 0; }
export RAYON_NUM_THREADS=1
L0=$(cut -d' ' -f1 /proc/loadavg)
if [ $((RANDOM%2)) = 0 ]; then ord="plain split"; else ord="split plain"; fi
for v in $ord; do
  if [ $v = plain ]; then res=$($PL $alg 3 $P | awk '{printf "{\"plain_ms\":%s,\"regions\":%s}", $4, $3}'); else res=$($B $alg 3 $P); fi
  echo "{\"problem\":\"$n\",\"alg\":\"$alg\",\"variant\":\"$v\",\"node\":\"$(hostname -s)\",\"load_start\":$L0,\"load_end\":$(cut -d' ' -f1 /proc/loadavg),\"result\":$res}" >> $o.tmp
done
mv $o.tmp $o
