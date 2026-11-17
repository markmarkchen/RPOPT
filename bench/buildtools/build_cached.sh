#!/bin/bash
# Fast cached cargo build of RPOPT examples on Negishi (run inside an sbatch job, never on the login node).
#
#   build_cached.sh <src-dir> <profile> <features|-> <example>...
#     src-dir   directory with Cargo.toml (the ppopt_rs/ tree, rsynced or checked out)
#     profile   gate | ab | release | profiling
#     features  comma-separated feature list, or - for the defaults only
#     example   example names (examples/<name>.rs); all are built in ONE cargo call
#   Prints one line per binary: its path in the binary cache.
#
# 1. Binary cache: $BC_CACHE/<key>/<profile>[+features]/<example>, key = src-<12 of src+Cargo.toml>-lock-<8 of
#    Cargo.lock>-ex-<12 of the requested example files and examples/support>-env-<12 of rustc -vV, the effective
#    RUSTFLAGS, .cargo/config.toml, BC_LINKER and CC>. All binaries present: print, exit.
# 2. Dependency snapshot: $BC_SNAP/<profile>-<key>.tar, the compiled dependencies (not rpopt) of one profile,
#    keyed by Cargo.lock, rustc -vV, profile, the [dependencies], [profile.<profile>] and [profile.release]
#    tables of Cargo.toml, the effective RUSTFLAGS and CC. Extracted into a private node-local target dir, so only the rpopt crate and the examples compile.
#    Missing: the first job builds it (the others wait up to 10 min, then build cold without saving).
# 3. One cargo call in a private node-local dir (/tmp/$USER-bc-<jobid>-<random>), sources and .cargo/ copied there with
#    fresh mtimes. .cargo/config.toml sets -C target-cpu=native: it is copied and RUSTFLAGS is left alone (an exported
#    RUSTFLAGS would replace the config's flags), except with a chosen linker, when the config flags are prepended.
# Time: the inner timeouts (12 min each) plus the snapshot wait (10 min) stay below the 40 min of build_job.sbatch.
# Environment: BC_JOBS (default SLURM_CPUS_PER_TASK or 8), BC_LINKER (default: the system linker; mold or gold are optional, no gain measured),
#   BC_CACHE (default ~/rpopt/bincache), BC_SNAP (default /scratch/negishi/hsuhsing/depcache), BC_NO_SNAPSHOT=1.
set -euo pipefail
[ $# -ge 4 ] || { echo "usage: $0 <src-dir> <profile> <features|-> <example>..." >&2; exit 2; }
# absolute paths first: the script re-executes itself after a cd and inside a namespace
SELF=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")
SRC=$(cd "$1" && pwd); P=$2; F=$3; shift 3; EXS=("$@")
ORIG=("$SRC" "$P" "$F" "${EXS[@]}")
[ "$F" = "-" ] && F=""
set +u; [ -f /etc/profile.d/modules.sh ] && source /etc/profile.d/modules.sh; set -u
export CC=${BC_CC:-gcc} CXX=${BC_CXX:-g++}   # not the login shell's CC (mpicc): cluster rule, and part of the cache key
JOBS=${BC_JOBS:-${SLURM_CPUS_PER_TASK:-8}}
BC_CACHE=${BC_CACHE:-$HOME/rpopt/bincache}
BC_SNAP=${BC_SNAP:-/scratch/negishi/hsuhsing/depcache}
MOLD=${BC_MOLD_DIR:-$HOME/rpopt/build-speed/tools/mold}
LINKER=${BC_LINKER:-default}
h() { sha256sum | cut -c1-"$1"; }

cd "$SRC"
# ---- flags: the effective RUSTFLAGS are the environment's, else those of .cargo/config.toml (target-cpu=native)
CFG=""; CFGH=none
if [ -f .cargo/config.toml ]; then
  CFG=$(sed -n 's/^rustflags *= *\[\(.*\)\]/\1/p' .cargo/config.toml | tr -d '",')
  CFGH=$(sha256sum .cargo/config.toml | cut -c1-16)
fi
EFF="${RUSTFLAGS:-$CFG}"
case $LINKER in
  mold) if [ -x "$MOLD/bin/mold" ]; then EFF="$EFF -C link-arg=-B$MOLD/libexec/mold"; export RUSTFLAGS="$EFF"; else echo "mold not found, default linker" >&2; LINKER=default; fi ;;
  gold) EFF="$EFF -C link-arg=-fuse-ld=gold"; export RUSTFLAGS="$EFF" ;;
  default) ;;
  *) echo "BC_LINKER must be mold, gold or default" >&2; exit 2 ;;
esac
# ---- binary cache key
SRCH=$( { find src -type f | LC_ALL=C sort | xargs sha256sum; sha256sum Cargo.toml; } | h 12)
LOCKH=$(sha256sum Cargo.lock | h 8)
EXH=$( { for e in "${EXS[@]}"; do sha256sum "examples/$e.rs" 2>/dev/null || { [ -d "examples/$e" ] && find "examples/$e" -type f | LC_ALL=C sort | xargs sha256sum; } || { echo "no example $e" >&2; exit 2; }; done
        [ -d examples/support ] && find examples/support -type f | LC_ALL=C sort | xargs sha256sum; } | h 12)
ENVH=$( { rustc -vV; echo "flags: $EFF"; echo "cfg: $CFGH"; echo "linker: $LINKER"; echo "cc: $CC"; "$CC" --version 2>&1 | head -1; } | h 12)
KEY=src-$SRCH-lock-$LOCKH-ex-$EXH-env-$ENVH
SUB=$P; [ -n "$F" ] && SUB=$P+$(echo "$F" | tr ',' '+')
OUT=$BC_CACHE/$KEY/$SUB
have_all=1; for e in "${EXS[@]}"; do [ -x "$OUT/$e" ] || have_all=0; done
if [ $have_all = 1 ]; then
  echo "bincache hit $KEY/$SUB" >&2
  for e in "${EXS[@]}"; do echo "$OUT/$e"; done; exit 0
fi

# ---- dependency snapshot key
# (the [dependencies] table and the tables of this profile and of release, which gate and ab inherit; other profiles do not matter)
DEPS=$(awk -v p="[profile.$P]" '/^\[/{s=($0=="[dependencies]"||$0==p||$0=="[profile.release]")} s' Cargo.toml)
SNAPH=$( { cat Cargo.lock; rustc -vV; echo "$P"; echo "$DEPS"; echo "$EFF"; echo "$CC"; } | h 16)
SNAP=$BC_SNAP/$P-$SNAPH.tar
PDIR=$P; [ "$P" = dev ] && PDIR=debug

# ---- fixed build path: absolute paths enter the fingerprints and the incremental state of the rpopt crate, so
# every job builds at the same path. Node-local /tmp is shared by the jobs of a node, so the job's private
# directory is bind-mounted at $FIX inside its own user and mount namespace (unshare -Urm); where that is not
# allowed, the private directory is used directly (dependencies still reuse; no incremental seed).
FIX=/tmp/$USER-rpbuild
if [ -z "${BC_INNS:-}" ]; then
  REAL=$(mktemp -d "/tmp/$USER-bc-${SLURM_JOB_ID:-0}-XXXXXX"); mkdir -p "$FIX"
  trap 'rm -rf "$REAL"' EXIT
  if unshare -Urm true 2>/dev/null; then
    rc=0
    BC_INNS=1 BC_REAL=$REAL unshare -Urm bash -c 'mount --bind "$BC_REAL" "$1" && shift && exec bash "$@"' _ "$FIX" "$SELF" "${ORIG[@]}" || rc=$?
    exit $rc
  fi
  B=$REAL
else
  B=$FIX
  trap 'rm -rf "$B"/* 2>/dev/null || true' EXIT
fi
mkdir -p "$B/target" "$BC_SNAP" "$OUT"
# only what cargo needs, with fresh mtimes: never newer-than-source surprises in a reused target dir
mkdir -p "$B/src" && cp -r "$SRC/Cargo.toml" "$SRC/Cargo.lock" "$SRC/src" "$SRC/examples" "$B/src/"
[ -d "$SRC/.cargo" ] && cp -r "$SRC/.cargo" "$B/src/"
TAG=${SLURM_JOB_ID:-0}.$(hostname -s)   # unique per job and node on the shared file system
export CARGO_BUILD_JOBS=$JOBS CARGO_TARGET_DIR=$B/target

use_snap=0
if [ -z "${BC_NO_SNAPSHOT:-}" ]; then
  [ -d "$SNAP.building" ] && find "$SNAP.building" -maxdepth 0 -mmin +30 -exec rm -rf {} +   # stale marker of a killed job
  waited=0
  while [ ! -f "$SNAP" ] && [ -d "$SNAP.building" ] && [ $waited -lt 600 ]; do sleep 10; waited=$((waited+10)); done
  [ -f "$SNAP" ] && use_snap=1
fi
t0=$(date +%s)
if [ $use_snap = 1 ]; then
  tar -xf "$SNAP" -C "$B/target"
  echo "snapshot $SNAP extracted in $(( $(date +%s) - t0 )) s" >&2
elif [ -z "${BC_NO_SNAPSHOT:-}" ] && mkdir "$SNAP.building" 2>/dev/null; then
  # first job for this key: compile the dependencies and the rpopt lib, save everything but the rpopt crate's own
  # artifacts (its incremental state stays in the snapshot: later builds of a nearby source version reuse most of it)
  trap 'rm -rf "$SNAP.building" "$B"/* 2>/dev/null || true; [ -n "${REAL:-}" ] && rm -rf "$REAL"' EXIT
  ( cd "$B/src" && timeout 12m cargo build --profile "$P" --lib ${F:+--features "$F"} >&2 )
  # (the lib just built stays in this job's target dir, so this job's own cargo call below has nothing to redo)
  tar -cf "$SNAP.tmp.$TAG" -C "$B/target" --exclude="./$PDIR/deps/*rpopt*" --exclude="./$PDIR/.fingerprint/rpopt-*" \
      --exclude="./$PDIR/examples" --exclude="./$PDIR/librpopt*" --exclude="./cargo-timings" . \
    && mv "$SNAP.tmp.$TAG" "$SNAP"
  echo "snapshot $SNAP written ($(du -sh "$SNAP" | cut -f1)) in $(( $(date +%s) - t0 )) s" >&2
fi

# ---- the build: one cargo call
ARGS=(); for e in "${EXS[@]}"; do ARGS+=(--example "$e"); done
t1=$(date +%s)
( cd "$B/src" && timeout 12m cargo build --profile "$P" ${F:+--features "$F"} "${ARGS[@]}" -v >"$B/build.log" 2>&1 ) \
  || { tail -30 "$B/build.log" >&2; echo "build failed" >&2; exit 1; }
n_fresh=$(grep -c ' Fresh ' "$B/build.log" || true); n_comp=$(grep -c ' Compiling ' "$B/build.log" || true)
echo "built in $(( $(date +%s) - t1 )) s (fresh $n_fresh, compiled $n_comp, snapshot $use_snap, linker $LINKER, flags: ${EFF:-none})" >&2
echo "compiled: $(grep ' Compiling ' "$B/build.log" | awk '{print $2}' | tr '\n' ' ')" >&2
for e in "${EXS[@]}"; do
  cp "$B/target/$PDIR/examples/$e" "$OUT/$e.tmp.$TAG" && mv "$OUT/$e.tmp.$TAG" "$OUT/$e"
  echo "$OUT/$e"
done
