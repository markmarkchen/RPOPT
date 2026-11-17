#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:09:00 --exclude=a420 -J bl_dis -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%j.err
# usage: sbatch --export=ALL,TAG=new1 bl_dis.sbatch : disassembly of the box chain functions (ymm use) from the replay binary
set -euo pipefail
D=/scratch/negishi/hsuhsing/boxloops
mkdir -p $D/out/dis
objdump -d --no-show-raw-insn -C $D/bin/$TAG/kernel_replay | awk '/^[0-9a-f]+ <.*>:$/{keep=($0 ~ /boxlp::/)} keep' > $D/out/dis/$TAG.box.s
grep -c ymm $D/out/dis/$TAG.box.s || true
grep -c xmm $D/out/dis/$TAG.box.s || true
wc -l $D/out/dis/$TAG.box.s
grep '^[0-9a-f]* <' $D/out/dis/$TAG.box.s | head -30
