#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=8 --mem=6G --time=00:25:00 --exclude=a420 -J rp_build -o /home/hsuhsing/rpopt/ci/logs/%x_%j.out -e /home/hsuhsing/rpopt/ci/logs/%x_%j.err
# usage: sbatch ~/rpopt/ci/build_job.sbatch <src-dir> <profile> <features|-> <example>...   (own job name, no singleton: private node-local dir)
set -euo pipefail
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
s=$(date +%s)
bash $HOME/rpopt/ci/build_cached.sh "$@"
echo "WALL $(( $(date +%s) - s )) s"
