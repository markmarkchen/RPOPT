#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J cm_attr -o /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%j.out -e /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%j.err
# Callgrind with --dump-instr=yes of main's solve_cg on pop_021 (5 solves): per-instruction cost for the attribution of inlined library lines.
set -euo pipefail
H=~/rpopt/chain-colmajor
export RAYON_NUM_THREADS=1
mkdir -p $H/out/attr
O=$H/out/attr/main.pop_021
valgrind --tool=callgrind --callgrind-out-file=$O.cg --dump-instr=yes --cache-sim=no --branch-sim=no --toggle-collect=solve_cg::run_solve $H/bin/solve_cg_main mplcp 5 /home/hsuhsing/rpopt/mplcp-build-speed/ab_prob/pop_021.json > $O.stdout 2> $O.valgrind.err
gzip -f $O.cg
