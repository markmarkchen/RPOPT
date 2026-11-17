#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -o /scratch/negishi/hsuhsing/buildan/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/buildan/logs/%x_%A_%a.err
# usage: sbatch -J ba_<kind> --array=.. --export=ALL,KIND=<kind> ba_task.sbatch   (OFF = array offset for chunks)
set -euo pipefail
D=/scratch/negishi/hsuhsing/buildan
i=$((SLURM_ARRAY_TASK_ID+${OFF:-0}))
export RAYON_NUM_THREADS=1 RPOPT_ONCE=1
node=$(hostname -s)
case $KIND in
 pair)   # 3 alternations x 46 problems
   alt=$((i%3)); li=$((i/3)); read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   o=$D/out/pair_${n}_$alt.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/gap_pair $P $w $((alt+1)));;
 ledger) # one cold solve with counters: i -> (problem, side)
   side=$((i%2)); li=$((i/2)); read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   [ $side = 0 ] && alg=mplcp || alg=$w
   o=$D/out/ledger_${n}_$alg.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/gap_ledger $alg $P);;
 census)
   side=$((i%2)); li=$((i/2)); read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   [ $side = 0 ] && alg=mplcp || alg=$w
   o=$D/out/census_${n}_$alg.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/lp_census --pair $P $alg);;
 total)
   set=$(echo ABCDEF | cut -c$((i%6+1))); li=$((i/6)); read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   o=$D/out/total_${n}_$set.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/hwc_total $P $w $set);;
 cnt)
   li=$i; read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   o=$D/out/cnt_${n}.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/hwc_total2 $P $w A);;
 hwc)    # 5 sets x 46 problems
   set=$(echo ABCDE | cut -c$((i%5+1))); li=$((i/5)); read n w P < <(sed -n "$((li+1))p" $D/probs.txt | awk '{print $1,$2,$4}')
   o=$D/out/hwc_${n}_$set.json; [ -s $o ] && exit 0
   res=$(timeout 540 $D/bin/hwc_pair $P $w $set 1);;
esac
echo "{\"node\":\"$node\",\"i\":$i,\"res\":$res}" > $o.tmp; mv $o.tmp $o
