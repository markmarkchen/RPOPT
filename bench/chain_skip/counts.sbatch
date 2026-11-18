#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J cs_counts -o /home/hsuhsing/rpopt/chain-skip/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-skip/logs/%x_%A_%a.err
# usage: sbatch --array=0-N counts.sbatch <manifest>   (line = "<problem> <MPLCP_CHAIN_SKIP_T>")
# One task = one (problem, setting): degen_profile (gate profile, counters only), one repetition. Output out/counts/<name>.T<T>.txt.
set -euo pipefail
H=~/rpopt/chain-skip
export RAYON_NUM_THREADS=1
read -r P BITS < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); OUT=$H/out/counts/$n.T$BITS.txt; mkdir -p $H/out/counts
[ -s $OUT ] && exit 0
export MPLCP_CHAIN_SKIP_T=$BITS
r=$($H/bin/degen_profile mplcp 1 $P)
echo -e "node\t$(hostname -s)\tbits\t$BITS\n$r" > $OUT.tmp
mv $OUT.tmp $OUT
