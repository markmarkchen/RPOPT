#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J cs_aud -o /home/hsuhsing/rpopt/chain-skip/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-skip/logs/%x_%A_%a.err
# usage: sbatch --array=0-N audit.sbatch <manifest>   line = "<name> <path> <cut> <bits>" (cut - = library default)
# Exact LP-per-row audit (box118_diag, AUDIT=1 AUDIT_ONLY=1): genuine drops of the chain builder, as in lp_cert2.md section 2.
set -euo pipefail
H=~/rpopt/chain-skip
read -r n p cut bits < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $1)
o=$H/out/aud/$n.cut$cut.b$bits.txt; mkdir -p $H/out/aud
[ -s $o ] && exit 0
export RAYON_NUM_THREADS=1 RPOPT_ENGCERT=1 RPOPT_LPDUAL=0 AUDIT=1 AUDIT_ONLY=1 MPLCP_CHAIN_THIN=$bits
[ "$cut" = "-" ] || export RPOPT_BOXCUT=$cut
$H/bin/box118_diag $p > $o.tmp
mv $o.tmp $o
