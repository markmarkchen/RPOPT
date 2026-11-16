#!/bin/bash
#SBATCH --job-name=wf_massesaudit
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=2
#SBATCH --mem=2500M
#SBATCH --time=06:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N masses_audit.sbatch <old-bins> <new-bins> <list> <outdir>   list lines: "<name> <path>"
# audit_solve of the old and the new build (sets + solver-side region dump), then set_audit (old build's pair_check/set_audit binaries)
set -euo pipefail
old=$HOME/rpopt/walk-fix/bins/$1
new=$HOME/rpopt/walk-fix/bins/$2
out=$4
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$3")
set -- $line
name=$1
path=$2
[ -s "$out/$name.audit" ] && exit 0
AUDIT_DUMP="$out/old.$name.reg" "$old/audit_solve" "$path" "$out/old.$name.txt" > /dev/null
AUDIT_DUMP="$out/new.$name.reg" "$new/audit_solve" "$path" "$out/new.$name.txt" > /dev/null
"$new/set_audit" "$path" "$out" "$name" > "$out/$name.audit.tmp"
mv "$out/$name.audit.tmp" "$out/$name.audit"
