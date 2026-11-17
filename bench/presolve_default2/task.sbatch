#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J pd2_task -o /home/hsuhsing/rpopt/pd2/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/pd2/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <kind> <manifest>   (CHUNK_OFF shifts the line)
#   tags: M0 = main (no presolve), O1 = fa99d0b3 default, N1 / N0 = this branch with the presolve on / off (RPOPT_DEP_ROWS); tag letter = binary, digit = dep
#   h:    "<tag> <alg> <name> <path>"            -> region_hash_<tree>, sorted sets in out/hash/<alg>_<tag>/<name>.{sets,out,err}; mplcp 540 s, others 280 s
#   hp:   "<alg> <name> <path> <tagA> <tagB>"    -> two runs in one task (B skipped when A failed), 280 s each
#   ws:   "<tag> <name> <file> <variant>"        -> walk_scale_<tree>, out/ws/<tag>/<name>.{sets,out,err}
#   dp:   "<tag> <name> <path>"                  -> dp_sets_N, out/dp/<tag>/<name>.{sets,out,err}
#   cost: "<tree O|N> <name> <path>"             -> presolve_cost_<tree> 9, out/cost/<tree>/<name>.out
#   time: "<problem> <alt> <reps|auto> <entries> <path>" -> time_task.py (alg_time_N), out_time/
set -euo pipefail
H=~/rpopt/pd2
kind=$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
export RAYON_NUM_THREADS=1
set -- $line
run_hash() {  # tag alg name path timeout
  local d=$H/out/hash/$2_$1; mkdir -p $d
  [ -s $d/$3.out ] && return 0
  echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$3.node
  local rc=0
  RPOPT_DEP_ROWS=${1:1:1} RPOPT_SETS_OUT=$d/$3.sets timeout $5 $H/bin/region_hash_${1:0:1} $2 $4 > $d/$3.out.tmp 2> $d/$3.err || rc=$?
  if [ $rc = 0 ]; then mv $d/$3.out.tmp $d/$3.out; else echo "rc=$rc" > $d/$3.fail; rm -f $d/$3.out.tmp $d/$3.sets; return $rc; fi
}
case $kind in
  h)
    to=280; [ $2 = mplcp ] && to=540
    run_hash $1 $2 $3 $4 $to || true ;;
  hp)
    run_hash $4 $1 $2 $3 280 && run_hash $5 $1 $2 $3 280 || true ;;
  ws)
    d=$H/out/ws/$1; mkdir -p $d
    [ -s $d/$2.out ] && exit 0
    RPOPT_DEP_ROWS=${1:1:1} timeout 540 $H/bin/walk_scale_${1:0:1} ~/rpopt/walk-fix/probs/$3 $4 $d/$2.sets > $d/$2.out.tmp 2> $d/$2.err
    mv $d/$2.out.tmp $d/$2.out ;;
  dp)
    d=$H/out/dp/$1; mkdir -p $d
    [ -s $d/$2.out ] && exit 0
    RPOPT_DEP_ROWS=${1:1:1} RPOPT_SETS_OUT=$d/$2.sets timeout 540 $H/bin/dp_sets_N $3 > $d/$2.out.tmp 2> $d/$2.err
    mv $d/$2.out.tmp $d/$2.out ;;
  cost)
    d=$H/out/cost/$1; mkdir -p $d
    [ -s $d/$2.out ] && exit 0
    timeout 540 $H/bin/presolve_cost_$1 9 $3 > $d/$2.out.tmp 2> $d/$2.err
    mv $d/$2.out.tmp $d/$2.out ;;
  time)
    set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
    python $H/N/ppopt_rs/bench/presolve_default2/time_task.py "$@" ;;
esac
