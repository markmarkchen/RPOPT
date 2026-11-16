# Hand-off: builder fix v3 (branch `builder-v3`)

Status: gate complete, ready for review. Not merged into main (the coordinator merges after review).

## Where things are

| what | where |
|---|---|
| branch | `builder-v3` in the worktree `.claude/worktrees/agent-a6052fdf3af939bcb` |
| commits | `11b442a` v3 code (previous implementer), `9f25ffc` parallel margin-test fix, then README, results, review note, MAP update, hand-off; main merged twice (no conflicts) |
| README | `ppopt_rs/README.md`, subsection "mplcp builder v3: what it costs and what it buys" (Correctness), plus a clause in the `mplcp` row |
| gate results | `ppopt_rs/bench/results/mplcp_builder_v3.md` |
| review note | `ppopt_rs/docs/review/changes/builder-v3.md` (MAP rows 5, 6, 8, 3c and the switch table updated in `docs/review/MAP.md`) |
| remote, reused | `~/rpopt/mplcp-audit/gate_lp/fin/` (sets, ten, parallel, `lim2/3`), `~/rpopt/mplcp-audit/time_lp/t9.*` (timing of 5 problems), binaries `bins/lpg/{m1e3,v3c}/region_hash` |
| remote, this gate | `~/rpopt/mplcp-v3/{out,time,jobs,man_*.txt,bins/v3p}` |

## What was reused and why it is valid

The previous implementer's last gate (arrays `ma_fin`, `ma_lpt`) used `v3c` and `m1e3`. A `diff -r` of their source trees against `git archive 11b442a` and `git archive 1e32363` (without `bench/`, `verification/`) shows no difference, and `bins/lpg/v3c` is newer than its sources. So gate items 1, 2 and the first five timing problems stand for `11b442a`. The parallel fix `9f25ffc` touches only `pivot_solve_par`; serial sets of the fixed build equal `v3c` on `masses3_N7`.

## What I ran

- QP classification of the 72 added regions (`extra_regions` on saved solutions of main and v3; 5 main solves with `RPOPT_SAVE`).
- Parallel (4 CPUs) repeats: found the missing release margin test in `pivot_solve_par`, fixed it, reran (3 problems).
- Timing for 5 more problems (50 tasks), 355/57 recount, the test suite on `9f25ffc`.

## Numbers to remember

- 157 problems: 0 lost, 72 added (64 QP-agree, 8 not).
- 341 of 355, 43 of 57 recovered; the 14 still missing have radius 1.0e-8 to 5.1e-8.
- Serial cost: `masses5_N4` 1.106, `masses5_N3` 1.078, `masses4_N5` 1.031, median of 10 problems 1.020; A/A 1.001.

## Needs a decision or a look

1. The ruling's "wrong additions 18 to 2 and 1 to 0" is not reproduced: against main `1e32363` there are 3 (`masses5_N4`) and 4 (`masses4_N5`) additions without QP agreement (1 and 3 if inside-the-set "no QP solution" is not counted). Which baseline and definition did the ruling use?
2. Two retry-built strays on `masses4_N5` (`[0,1,2,71,78]`, `[31,41,57,60,87]`) lie outside the feasible set by 3.2e-5 and 2.0e-8 at the diagnostic's centre but passed the margin test. Check that the test and the diagnostic use the same centre.
3. `masses5_N3` costs +7.8%, not in the ruling.
4. Out of scope and not done: the LP fix, release limit 2 (measured once: two fewer regions on `masses4_N5`), the preprocessing row cutoff.

## Cleanup done

Cargo target directory `/scratch/negishi/hsuhsing/mplcp-v3/` deleted. No jobs of mine are left in the queue. `~/rpopt/ci/src/builder-v3` and `~/rpopt/ci/run/builder-v3` are the CI copies and can be deleted after the merge.

## Update after the review (branch `builder-v3-fix`)

Not merged. Commits: review saved; F1; F2a; F2b; rescued-tableau fix; F3 and F5 docs; tools (`margin_probe`, `extra_regions_sol`); docs. Remote: `~/rpopt/mplcp-v3fix/` (bins `f1`, `out`, `time`, `jobs`); CI copy `~/rpopt/ci/src/v3fix`, `~/rpopt/ci/run/v3fix`.

- Serial gate on the fixed build: sets identical to `v3c` on 157 problems, 0 lost against main, 72 added (62 QP agree, 4 QP none with the centre inside, 2 QP other, 4 above radius 1e-6); 341/355 and 43/57; suite 158 passed, 0 failed, 3 ignored; cost `masses5_N4` 1.105, `masses4_N5` 1.040, `masses5_N3` 1.078 (A/A 0.997 to 1.008).
- E2: the stray margins (3.2e-5, 2.0e-8) do not reproduce; all margins positive; F6 not implemented. E3: memo off gives identical sets.
- `left` is nonzero on 8 problems (216 `masses4_N5`, 558 `masses5_N4`): completeness is not proven there. The earlier `left = 0` was a parallel run where the value was never stored.
- **Parallel parity of release (review F4) is not checked, because parallel work is deferred.** E1 was dropped by the user's scope change.
- Remote cleanup: the cargo target `/scratch/negishi/hsuhsing/mplcp-v3fix/` is deleted.
