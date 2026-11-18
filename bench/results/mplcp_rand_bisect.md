# mplcp rand_* slowdown since goal status 6: bisect

Question: goal status 7 found mplcp 3% to 6% slower than goal status 6 on five problems. Which merge?

## Setup

- Binaries: release `alg_time` (target-cpu=native, no extra features), built with `build_job.sbatch`, mplcp, `RAYON_NUM_THREADS=1`.
- Labels (sources): A = 8b22949c (goal status 6; sources identical to b5aec56a), A2 = d9435c42 (just before the chain-thin repairs: the degen_profile instrumentation, feature-gated), B = 507f59cc (chain thin, `MPLCP_CHAIN_THIN=2`), C = 41533d22 (chain skip, T = 3.667), D = 59fdbce8 (allocation cut, current main). Two more runs of D: `D_noskip` (`MPLCP_CHAIN_SKIP_T=0`) and `D_nothin` (`MPLCP_CHAIN_THIN=0`). `A#2` is a second copy of A (the A/A pair). B and D were bincache hits (sources shared with earlier builds).
- Each 1-CPU task (`--mem=1G`, `--exclude=a420`) is one problem and one alternation: all eight labels, one `alg_time` run each (one warm-up solve plus the timed solve; 10 solves for pop_016), in shuffled order. 9 alternations per problem, 45 tasks, all COMPLETED. Region counts are equal across labels on every problem.
- Scripts: `bench/rand_bisect/` (`sync.sh`, `time_task.py`, `time.sbatch`, `manifest.txt`, `analyze.py`). Raw per-task json (order, times, node, load): `bench/results/mplcp_rand_bisect_raw/`.

## Result: median (min-max) of label time / A time over 9 alternations

| problem | A (s) | A#2 (A/A) | A2 | B | C | D | D, skip off | D, thin off |
|---|---|---|---|---|---|---|---|---|
| rand_t10_x5_m20_s0 | 1.03 | 0.999 (0.991-1.015) | 0.997 | 1.019 (1.006-1.025) | 1.007 | 1.011 (0.997-1.033) | 1.002 | 1.006 |
| rand_t8_x5_m20_s1 | 1.196 | 1.003 (0.994-1.087) | 1.000 | 1.020 (1.011-1.033) | 1.011 | 1.003 (0.994-1.093) | 1.007 | 1.012 |
| rand_t8_x6_m18_s0 | 1.057 | 1.001 (0.987-1.007) | 1.002 | 1.016 (1.004-1.023) | 1.010 | 1.008 (0.983-1.012) | 1.017 | 1.008 |
| rand_t10_x5_m20_s1 | 3.012 | 1.001 (0.994-1.017) | 0.996 | 1.014 (1.004-1.029) | 1.006 | 1.008 (0.998-1.016) | 1.005 | 1.014 |
| pop_016 | 0.0537 | 0.999 (0.945-1.017) | 0.998 | 1.020 (0.963-1.036) | 1.017 | 1.009 (0.949-1.032) | 1.011 | 1.013 |

Nodes a011, a014, a019, a020 (33 of 45 tasks on a020); load at start 18 to 37 (one task at 101). The binaries are identified by the sources `sync.sh` copied for each label; no md5 or bincache key was recorded, and `time_task.py` does not check the return code of each run (every record has a positive time and the expected region count).

## Reading

- The rise of 3% to 6% is not reproduced. Current main (D) is 1.003 to 1.011 of A, and the A/A pair is 0.999 to 1.003. Each problem's D/A min-max includes 1, but pooled over the four rand problems D/A is 1.008 with 30 of 36 tasks above 1 (A/A: 1.001, 19 of 36), so a residual of about 0.8% is resolved.
- The only step with a consistent signature is B, the chain-thin merge: 1.014 to 1.020 on all five problems, with a narrow min-max on the 1 s problems (1.004 to 1.033). The instrumentation (A2) costs nothing (0.996 to 1.002). C and D then come back down to 1.003 to 1.011.
- The switches do not undo a rise, because there is no rise of the size reported to undo: `MPLCP_CHAIN_THIN=0` on D gives 1.006 to 1.014, `MPLCP_CHAIN_SKIP_T=0` gives 1.002 to 1.017, both within about 1% of D itself (the single-problem spread is wider than that).
- So about 1% to 2% of slowdown at most sits on B, about 1% remains on D, and the remaining 2% to 5% in goal status 7 is not in the sources. Likely causes are the node mix or load of the goal status 6 baseline run (its A numbers came from different nodes and moments) rather than a code change. A pairwise run on shared nodes, as here, is the better comparison.
- The degen_profile counter run (chain-skip fires, engine LPs, fallbacks on the worst problem) was not done: with no rise above 2% there is nothing for it to explain.
- B's step is real: B/A#2 agrees (1.013 to 1.019), B/D is 1.010 pooled (30 of 36 above 1), and C/B is 0.990 to 0.994, so the chain skip recovers about half of it (the skip bypasses the box chain). `MPLCP_CHAIN_THIN=0` on D is 1.003 of D pooled (24 of 36), so the switchable repair is not the cost; it sits in unswitched `boxlp.rs` code or in code layout. B with `MPLCP_CHAIN_THIN=0` was not run and would decide it. A residual of about 1% matches the chain-thin note (`mplcp_chain_thin.md` line 75, 1.008 on rand_t8_x5_m20_s1).
- Reviewed by Fable (`docs/review/reviews/rand-bisect.md`): table reproduced exactly from the 45 records; wording fixes applied.
