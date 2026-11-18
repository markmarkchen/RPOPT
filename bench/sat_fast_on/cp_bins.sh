#!/bin/bash
# usage: cp_bins.sh <main|br> <build job id>...   copy the binaries of those build jobs from the bincache (paths in the build logs) to ~/rpopt/sat-fast-on/bin/<name>_<main|br>
set -euo pipefail
D=~/rpopt/sat-fast-on/bin
v=$1; shift
for j in "$@"; do
  for f in $(grep bincache ~/rpopt/ci/logs/sat-fast-on-build_$j.out); do cp $f $D/$(basename $f)_$v; echo $D/$(basename $f)_$v; done
done
