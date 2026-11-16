#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=01:00:00 -J st_feat -o /scratch/negishi/hsuhsing/structure_work/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/structure_work/logs/%x_%A_%a.err
# manifest line: <name> <file>   (MAN env var; OUTD output subdir)
set -euo pipefail
S=/scratch/negishi/hsuhsing/structure_work
line=$(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $MAN)
n=$(echo $line | cut -d' ' -f1); f=$(echo $line | cut -d' ' -f2)
D=$S/out/${OUTD:-feat}; mkdir -p $D
[ -s $D/$n.json ] && { echo skip; exit 0; }
export RAYON_NUM_THREADS=1
case " ${REGLIST:-} " in *" $n "*) export STRUCT_REGIONS=$D/$n.regions.tsv;; esac
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" >&2
$S/${BINDIR:-bin}/structure_feat $f ${GRAM:-400} > $D/$n.json.tmp
mv $D/$n.json.tmp $D/$n.json
head -c 300 $D/$n.json; echo
