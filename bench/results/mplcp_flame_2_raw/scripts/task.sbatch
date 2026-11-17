#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=04:00:00 -J df_cg -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
read n alg < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $R/list.txt)
o=$R/out/${n}__${alg}
[ -s $o.cg ] && { echo skip; exit 0; }
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
export RAYON_NUM_THREADS=1
valgrind --tool=callgrind --callgrind-out-file=$o.cg.tmp $R/bin/flame_solve $alg $R/prob/$n.json
mv $o.cg.tmp $o.cg
set +u; source /etc/profile.d/modules.sh; set -u
callgrind_annotate --inclusive=yes $o.cg > $o.incl.txt
callgrind_annotate --inclusive=no $o.cg > $o.self.txt
callgrind_annotate --tree=caller --inclusive=yes $o.cg > $o.tree.txt 2>/dev/null || true
