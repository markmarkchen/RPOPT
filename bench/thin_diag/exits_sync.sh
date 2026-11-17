#!/bin/bash
# usage: bench/thin_diag/exits_sync.sh   (from ppopt_rs/): copies sources (with .cargo/) to ~/rpopt/thin-exits/src/ppopt_rs on Negishi, problems from thin-diag
set -euo pipefail
R=negishi.rcac.purdue.edu
ssh $R 'mkdir -p ~/rpopt/thin-exits/src/ppopt_rs ~/rpopt/thin-exits/logs ~/rpopt/thin-exits/out/prof ~/rpopt/thin-exits/out/log; ln -sfn ~/rpopt/thin-diag/probs ~/rpopt/thin-exits/probs'
rsync -a --delete --exclude=target --exclude='bench/results*' --exclude='bench/problems*' --exclude=python --exclude=verification ./ $R:rpopt/thin-exits/src/ppopt_rs/
rsync -a bench/thin_diag/exits_task.sbatch bench/thin_diag/exits_manifest.txt $R:rpopt/thin-exits/
ssh $R 'ls ~/rpopt/thin-exits ~/rpopt/thin-exits/probs/'
