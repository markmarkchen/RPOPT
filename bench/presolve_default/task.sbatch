#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J pd_task -o /home/hsuhsing/rpopt/pd/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/pd/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <kind> <manifest>   (CHUNK_OFF shifts the line)
#   det:   "<name> <path>"                       -> dep_rows_pd x3 (load without presolve, certification of every row, its time); out/det/<name>.out
#   hash:  "<alg> <dep 0|1> <name> <path>"        -> region_hash_pd, sorted sets in out/hash/<alg>_dep<dep>/<name>.{sets,out,err}; mplcp 540 s, others 280 s
#   hashp: "<alg> <name> <path>"                  -> d0 then d1 in one task (d1 skipped when d0 failed or timed out), 280 s each
#   ws:    "<dep 0|1> <name> <file> <variant>"    -> walk_scale_pd (mplcp walk variants), out/ws/dep<dep>/<name>.{sets,out,err}
#   loc:   "<alg> <name> <path> <maxn>"           -> dep_locate_pd point location, out/loc/<alg>/<name>.out
set -euo pipefail
H=~/rpopt/pd
kind=$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
export RAYON_NUM_THREADS=1
set -- $line
run_hash() {  # alg dep name path timeout
  local d=$H/out/hash/$1_dep$2; mkdir -p $d
  [ -s $d/$3.out ] && return 0
  echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$3.node
  local rc=0
  RPOPT_DEP_ROWS=$2 RPOPT_SETS_OUT=$d/$3.sets timeout $5 $H/bin/region_hash_pd $1 $4 > $d/$3.out.tmp 2> $d/$3.err || rc=$?
  if [ $rc = 0 ]; then mv $d/$3.out.tmp $d/$3.out; else echo "rc=$rc" > $d/$3.fail; rm -f $d/$3.out.tmp $d/$3.sets; return $rc; fi
}
case $kind in
  det)
    out=$H/out/det; mkdir -p $out
    [ -s $out/$1.out ] && exit 0
    { for i in 1 2 3; do $H/bin/dep_rows_pd $2; done; } > $out/$1.out.tmp 2> $out/$1.err
    mv $out/$1.out.tmp $out/$1.out ;;
  hash)
    to=280; [ $1 = mplcp ] && to=540
    run_hash $1 $2 $3 $4 $to || true ;;
  hashp)
    run_hash $1 0 $2 $3 280 && run_hash $1 1 $2 $3 280 || true ;;
  ws)
    d=$H/out/ws/dep$1; mkdir -p $d
    [ -s $d/$2.out ] && exit 0
    RPOPT_DEP_ROWS=$1 timeout 540 $H/bin/walk_scale_pd ~/rpopt/walk-fix/probs/$3 $4 $d/$2.sets > $d/$2.out.tmp 2> $d/$2.err
    mv $d/$2.out.tmp $d/$2.out ;;
  time)
    # "<problem> <alt> <reps|auto> <entries> <path>": paired entries in shuffled order (time_task.py), out_time/<problem>.<alt>.<entries>.json
    set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
    python $H/src/bench/presolve_default/time_task.py "$@" ;;
  loc)
    d=$H/out/loc/$1; mkdir -p $d
    [ -s $d/$2.out ] && exit 0
    timeout 560 $H/bin/dep_locate_pd $3 $4 $1 > $d/$2.out.tmp 2> $d/$2.err
    mv $d/$2.out.tmp $d/$2.out ;;
esac
