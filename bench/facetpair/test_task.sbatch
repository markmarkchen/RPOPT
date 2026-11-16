#!/bin/bash
#SBATCH --job-name=fp_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/facetpair/logs/%x_%A_%a.out
# usage: sbatch --array=0-5 test_task.sbatch <bins>; one test binary per task, run from the crate root
set -euo pipefail
names=(mplcp_facet_pair mplcp_undecided mplcp_certificate mplcp_rows mplcp_tableau_law lp_status)
t=${names[$SLURM_ARRAY_TASK_ID]}
cd $HOME/rpopt/facetpair/src/${SRC:-new}/ppopt_rs
$HOME/rpopt/facetpair/bins/$1/tests/$t --test-threads=1
