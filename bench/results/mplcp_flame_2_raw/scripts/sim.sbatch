#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=03:00:00 -J df_sim -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
read n alg < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $R/simlist.txt)
o=$R/sim/${n}__${alg}
[ -s $o.cg ] && { echo skip; exit 0; }
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
export RAYON_NUM_THREADS=1
valgrind --tool=callgrind --cache-sim=yes --branch-sim=yes --callgrind-out-file=$o.cg.tmp $R/bin/flame_solve $alg $R/prob/$n.json
mv $o.cg.tmp $o.cg
set +u; source /etc/profile.d/modules.sh; set -u
for ev in Ir Dr Dw D1mr D1mw DLmr DLmw Bc Bcm Bi Bim; do
  callgrind_annotate --show=$ev --inclusive=no $o.cg > $o.$ev.txt
done
