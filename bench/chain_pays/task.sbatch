#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J chain-pays -o /home/hsuhsing/rpopt/chain-pays/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-pays/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <manifest>   (line = "<problem> <dir>")
# One task = one problem, gate profile, one repetition: degen_profile mplcp (counters, plus the per-build region log of one extra solve), then
# the same with the box chain off (CHAIN_OFF=1, the shared builder; counters only). Outputs out/<problem>.json, .reglog, .off.json, .node.
set -euo pipefail
H=~/rpopt/chain-pays
export RAYON_NUM_THREADS=1
read -r P D < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
O=$H/out/$P
[ -s $O.json ] && [ -s $O.off.json ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $O.node
if [ ! -s $O.json ]; then
  DEGPROF_REGLOG=$O.reglog.tmp $H/bin/degen_profile mplcp 1 $H/probs/$P.json > $O.json.tmp
  mv $O.reglog.tmp $O.reglog
  mv $O.json.tmp $O.json
fi
CHAIN_OFF=1 $H/bin/degen_profile mplcp 1 $H/probs/$P.json > $O.off.json.tmp
mv $O.off.json.tmp $O.off.json
