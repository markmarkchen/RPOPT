#!/bin/bash
# usage: cp_br.sh <gate build job id> <release build job id>   copy the branch binaries from the bincache (paths in the build logs) to ~/rpopt/sat-fast-on/bin/<name>_br
set -euo pipefail
D=~/rpopt/sat-fast-on/bin
for j in "$@"; do
  for f in $(grep bincache ~/rpopt/ci/logs/sat-fast-on-build_$j.out); do cp $f $D/$(basename $f)_br; echo $D/$(basename $f)_br; done
done
