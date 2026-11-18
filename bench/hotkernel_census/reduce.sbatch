#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J hk_red -o /home/hsuhsing/rpopt/hotkernel-census/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/hotkernel-census/logs/%x_%A_%a.err
# usage: sbatch --array=0-N reduce.sbatch <manifest>   (line starts with the problem name). Per-instruction attribution with inline folding (reduce.py)
# and the per-function self table (callgrind_annotate) of out/cg/<problem>.cg.gz -> out/red/<problem>.json.gz, <problem>.self.txt.gz
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
H=~/rpopt/hotkernel-census
p=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1 | cut -d' ' -f1)
mkdir -p $H/out/red
O=$H/out/red/$p
[ -s $O.json.gz ] && [ -s $O.self.txt.gz ] && exit 0
n=$(cat $H/out/cg/$p.nsolves)
python $H/scripts/reduce.py $H/out/cg/$p.cg.gz $H/bin/solve_cg_prof $n $O.json.gz
gunzip -c $H/out/cg/$p.cg.gz > /tmp/$USER-hk-$SLURM_JOB_ID.cg
callgrind_annotate --inclusive=no --auto=no --threshold=100 /tmp/$USER-hk-$SLURM_JOB_ID.cg | gzip > $O.self.txt.gz
rm -f /tmp/$USER-hk-$SLURM_JOB_ID.cg
