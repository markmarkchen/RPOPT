#!/bin/bash
# usage: bench/rand_bisect/sync.sh   (from the repo root, branch bisect-rand)
# Exports ppopt_rs/{Cargo.toml,Cargo.lock,src,examples,.cargo} of each candidate commit to ~/rpopt/bisect-rand/src-<label>, scripts to scripts/.
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/bisect-rand/{logs,out/time,bin,scripts}'
# label commit
for p in A:8b22949c A2:d9435c42 B:507f59cc C:41533d22 D:59fdbce8; do
  l=${p%%:*}; c=${p##*:}
  T=$(mktemp -d)
  git archive $c ppopt_rs/Cargo.toml ppopt_rs/Cargo.lock ppopt_rs/src ppopt_rs/examples ppopt_rs/.cargo | tar -x -C $T
  rsync -a --delete $T/ppopt_rs/ $R:rpopt/bisect-rand/src-$l/
  rm -rf $T
done
rsync -a bench/rand_bisect/ $R:rpopt/bisect-rand/scripts/ 2>/dev/null || rsync -a ppopt_rs/bench/rand_bisect/ $R:rpopt/bisect-rand/scripts/
