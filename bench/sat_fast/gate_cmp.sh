#!/bin/bash
# Compares the sorted region sets of SATFAST=0 and =1 per (kind, dep). Run where out/gate_<suffix> is (the cluster; plain cmp of text files).
# usage: gate_cmp.sh <out/gate_sf dir>
d=$1
for k in hash ws; do
  for dep in 0 1; do
    a=$d/${k}_sf0_dep$dep; b=$d/${k}_sf1_dep$dep
    tot=0; same=0; samehash=0; bad=""
    for f in $a/*.out; do
      n=$(basename $f .out); tot=$((tot+1))
      if cmp -s $a/$n.sets $b/$n.sets; then same=$((same+1)); else bad="$bad $n"; fi
      if cmp -s $f $b/$n.out; then samehash=$((samehash+1)); fi
    done
    echo "$k dep$dep tasks $tot sets_identical $same out_identical $samehash missing_sf1 $(ls $b/*.out 2>/dev/null | wc -l) differ:$bad"
  done
done
