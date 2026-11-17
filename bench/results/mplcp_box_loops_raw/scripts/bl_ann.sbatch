#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -J bl_ann -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.err
# usage: sbatch --export=ALL,TAG=base,SRCTGZ=base.tgz,SRCDIR=/tmp/hsuhsing-bl-46065724,FILES="pop_021__mplcp.box.cg rand_t10__mplcp.box.cg" bl_ann.sbatch
# per-line callgrind annotation of boxlp.rs (the source tree is unpacked at the path the binary was built from)
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; set -u
D=/scratch/negishi/hsuhsing/boxloops
mkdir -p $SRCDIR/src && cd $SRCDIR/src && tar -m -xzf $D/$SRCTGZ
for f in $FILES; do
  cg=$D/out/$TAG/$f.cg
  callgrind_annotate --auto=yes --show-percs=no $cg > $D/out/$TAG/$f.full.txt 2>&1 || true
  awk '/^-- Auto-annotated source:/{on=($0 ~ /ppopt_rs\/src\/boxlp.rs/ || $0 ~ /ppopt_rs\/src\/linalg.rs/ || $0 ~ /mpqp_utils.rs/ || $0 ~ /mplcp_build.rs/)} on' $D/out/$TAG/$f.full.txt > $D/out/$TAG/$f.src.txt
  grep -n 'Auto-annotated source' $D/out/$TAG/$f.full.txt | cut -c1-200 > $D/out/$TAG/$f.hdrs.txt
  gzip -f $D/out/$TAG/$f.full.txt
done
rm -rf $SRCDIR
