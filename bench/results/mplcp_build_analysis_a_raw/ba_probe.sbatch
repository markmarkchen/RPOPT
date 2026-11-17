#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:03:00 --exclude=a420 -J ba_probe -o /scratch/negishi/hsuhsing/buildan/logs/%x_%j.out -e /scratch/negishi/hsuhsing/buildan/logs/%x_%j.err
D=/scratch/negishi/hsuhsing/buildan
hostname; cat /proc/sys/kernel/perf_event_paranoid
for s in A B C D E; do echo "== set $s"; $D/bin/hwc_pair x x $s 1 probe; done
echo "== real, pop_054 set A"; $D/bin/hwc_pair $D/src/bench/problems_large/pop_054.json combinatorial_graph A 1 | cut -c1-1500
