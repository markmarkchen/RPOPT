#!/bin/bash
# hw manifest of the three losers: <problem path> <reps> <alt>
P=/home/hsuhsing/rpopt/mplcp-build-speed/base/ppopt_rs/bench/problems_large
for a in 0 1 2; do for n in pop_014 pop_059 pop_009; do echo "$P/$n.json 20 $a"; done; done
