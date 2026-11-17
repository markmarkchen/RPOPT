#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J bs_ymm -o /home/hsuhsing/rpopt/build-speed/logs/%x_%j.out -e /home/hsuhsing/rpopt/build-speed/logs/%x_%j.err
# usage: sbatch ymm_task.sbatch <binary>...   prints the number of ymm (AVX2) instructions per binary: tens of thousands = target-cpu=native
set -euo pipefail
for b in "$@"; do echo "$(objdump -d "$b" | grep -c ymm) $b"; done
