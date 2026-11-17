# Build speed on Negishi: profile `ab`, dependency snapshot, linkers

Task build-speed, 2026-11-17. Source: main 015fb007 (`ppopt_rs/`). Rust 1.92 on the nodes (x86, AMD EPYC 7763).
Scripts: `ppopt_rs/bench/build/` (`build_cached.sh`, `build_job.sbatch`, `bs_measure.sh`, `ab_task.py`, `ab_check.sbatch`,
`val_task.sbatch`, `plain_build.sbatch`). Raw logs and `cargo --timings` pages: `~/rpopt/build-speed/{logs,out}` on Negishi.

## Result in one table

Wall seconds of one build job (8 CPUs, node-local directory, `region_hash` and `alg_time`/`mplcp_bench` built in one cargo call).
"One-line change" appends one unused public function to `src/algorithms/mplcp.rs`. Nodes were loaded with 40 to 100 of
their 128 cores by other jobs, so read each entry as +-20%.

| Profile | Cold, plain cargo | One-line change, warm directory (old way for a builder that keeps its target dir) | Snapshot: dependencies only, one-line change | Snapshot with incremental seed (final), one-line change |
|---|---|---|---|---|
| `gate` (no LTO) | 56 to 73 | 20 to 31 | 41 | **22 to 23** |
| `ab` (thin LTO, new) | 59 to 63 | 29 | 42 | **32** |
| `release` (fat LTO) | 148 to 160 | 129 | 135 to 136 | 134 to 136 |

- Cold, plain cargo is what every job paid until now (node-local `/tmp`, nothing to reuse). The snapshot turns the
  cold column into the last two columns: dependencies are extracted in 0 to 1 s and only the `rpopt` crate compiles
  (`cargo build -v`: 66 `Fresh`, one `Compiling`, the `rpopt` crate).
- Snapshot creation (first job for a profile, once per Cargo.lock, rustc and profile tables): gate 51 s, ab 35 s,
  release 92 s, tarball 209 to 273 MB on `/scratch/negishi/hsuhsing/depcache`.
- Warm directory means a second build in the same target dir, which the node-local rule rules out for teammates;
  it is the floor the snapshot approaches.
- Earlier figures in memory (gate 3.2 s after a one-file change, 42 s cold) are not reproduced: here a gate rebuild
  costs 20 to 31 s because the changed module's codegen units are recompiled; cold was 56 to 73 s on loaded nodes.
- A binary already in the binary cache costs 0 s (`bincache hit`).

## Where the time goes (`cargo build --timings`, plain cold build, default linker)

| Phase (wall s) | gate | ab | release |
|---|---|---|---|
| Dependencies (66 crates, 8 CPUs; nalgebra alone 11.5 s in gate) | 26 | 19 | 19 |
| `rpopt` lib: frontend (rmeta ready) | 13 | 8 | 9 |
| `rpopt` lib: total including codegen | 45 | 17 | 74 (one codegen unit) |
| Examples (compile, LTO and link; the two run in parallel) | 2.4 | 15 and 24 (thin LTO) | 47 and 55 (fat LTO) |
| Whole job | 73.5 | 61 | 148 |

After a one-line change: gate lib 29 s (frontend 1.6 s, the rest codegen of changed units) + examples 1.4 s;
ab lib 5 s + examples 15 and 24 s; release lib 73 s + examples 47 and 55 s (no incremental state under fat LTO).
So in `ab` and `release` the per-example LTO is the cost, not the lib: build only the examples a run needs, all in one
cargo call so that they run in parallel, and never `--examples`. Linking itself is a small share (below).

## Linker: mold and lld

- `lld`: not installed on Negishi, no clang, no `ld.lld` in the Rust sysroot (Red Hat packaged rustc). Not tried.
- `gold` (`/usr/bin/ld.gold`) is installed. `mold` 2.40.4 runs from a user directory (static release binary from
  github, `~/rpopt/build-speed/tools/mold`, no root). The system gcc is 8.5 and does not know `-fuse-ld=mold`, so mold is
  selected with `-C link-arg=-B<dir with an ld symlink to mold>`.
- No gain, because the link of a 4 MB binary is a small part of a build:

| Profile and linker | Cold | One-line change | Second one-line change | Node load |
|---|---|---|---|---|
| gate, default | 56.5 | 21.1 | 19.8 | 41 |
| gate, gold | 54.0 | 20.6 | 18.1 | 73 |
| gate, mold | 66.2 | 25.1 | 22.3 | 104 |
| ab, default | 62.7 | 29.1 | 29.2 | 41 |
| ab, mold | 59.0 | 27.2 | 27.7 | 41 |

  Differences are within the load noise (other runs of gate/default gave 73.5 and 30.8 at load 100). The script keeps
  the system linker; `BC_LINKER=mold|gold` switches (a different RUSTFLAGS, so a separate snapshot).

## Profile `ab` against `release`: does the A/B ratio carry over?

`ab` = `release` with `lto = "thin"`, `codegen-units = 16`, `incremental = true`. An A/B experiment builds both source
versions with `ab`; the absolute slowdown of thin LTO should cancel in the ratio. Check (1-CPU tasks, array 46125829,
one task per (profile, problem, alternation); each task runs `alg_time mplcp` of binary A, A again ("A2") and B, in an
order shuffled per task; 5 alternations; `RAYON_NUM_THREADS=1`; one node per problem group, a013 for the two larger problems):

- A = main 015fb007, B = main with the three boxlp commits 706c90b7, 74dc54e0, 6bba588a reverted (the branch-free
  loops of the revised simplex), so B/A is a known small effect, A2/A is the A/A noise.
- Both pairs were built with the same profile (`release` and `ab`).

| Problem (regions, A time in release) | A/A release | A/A ab | B/A release | B/A ab |
|---|---|---|---|---|
| pop_009 (63, 2.0 ms) | 1.003 (0.994 to 1.008) | 0.999 (0.993 to 1.007) | 1.003 (0.998 to 1.011) | 0.996 (0.994 to 1.001) |
| masses3_N3 (955, 160 ms) | 1.001 (0.989 to 1.005) | 0.999 (0.998 to 1.002) | 1.025 (1.020 to 1.039) | 1.032 (1.030 to 1.043) |
| masses4_N3 (2954, 1.43 s) | 0.998 (0.985 to 1.002) | 0.994 (0.958 to 1.004) | 1.034 (1.027 to 1.042) | 1.043 (1.010 to 1.047) |

Medians over 5 alternations, range in parentheses. The ratio under `ab` agrees with `release` to 0.7 to 0.9 percentage
points on the two problems with an effect (1.032 against 1.025, 1.043 against 1.034) and on the one without (0.996
against 1.003), inside the A/A spread of the same tasks. Absolute time of the same source under `ab` against `release`
(A, median): 1.017 (pop_009), 1.046 (masses3_N3), 1.035 (masses4_N3), the roughly 5% thin-LTO cost seen before. So `ab` is
fit for deciding an A/B experiment whose effect exceeds about 2%; smaller effects, and every headline number, need
`release`. Only one known effect of about 3% was available: an effect of 10% or more is not covered by this check.

## Equality of the binaries

`region_hash mplcp` on pop_004, pop_009, pop_014, masses3_N2, masses3_N3, binaries built by plain cold cargo (`bs_plain`)
against the final `build_cached.sh` pipeline (snapshot, fixed path, incremental seed, source with the one-line change),
for `gate` and for `release`: all 10 hash lines are identical (regions 247, 63, 19, 169, 955; the gate and release hashes
are also equal to each other). An earlier pipeline version (snapshot without incremental seed) matched the same 10.

## How `build_cached.sh` works and its pitfalls

`bash ~/rpopt/ci/build_cached.sh <src-dir> <profile> <features|-> <example>...` inside an sbatch job; prints one cache path per example.
`sbatch ~/rpopt/ci/build_job.sbatch <src-dir> <profile> <features|-> <example>...` is the 8-CPU job wrapper
(job name `rp_build`, no singleton, `--exclude=a420`, 6 GB; copy it and rename the job for your own task).

1. Binary cache `~/rpopt/bincache/src-<12 of src and Cargo.toml>-lock-<8>-ex-<12 of the requested examples and
   examples/support>/<profile>[+features]/<example>`. The key is a content hash (no git needed); all requested binaries present
   means exit at once. The older keys made from git tree hashes are not recognised.
2. Snapshot key = Cargo.lock, `rustc -vV`, profile, the `[dependencies]`, `[profile.<profile>]` and `[profile.release]`
   tables of Cargo.toml, RUSTFLAGS. The rpopt features are not in the key (the one optional dependency, mimalloc, is built
   with the defaults; `--no-default-features` just leaves it unused, and a non-default dependency feature set would simply
   compile that dependency again). Missing snapshot: the first job compiles dependencies and the rpopt lib, saves the
   target dir without the rpopt crate's own artifacts, keeps its incremental state, and goes on to build; other jobs wait
   up to 10 min for it (stale `.building` markers older than 30 min are removed). Delete `depcache/<profile>-*.tar` to
   refresh the incremental seed after the sources have drifted far from the first requester's.
3. Fixed path: absolute paths enter cargo's fingerprints and rustc's incremental state, and `/tmp` is shared by the jobs on a node,
   so the job's private directory is bind-mounted at `/tmp/$USER-rpbuild` inside its own user and mount namespace
   (`unshare -Urm`, which Negishi allows). Without it the script builds in the private directory (dependencies still reuse
   since registry crates are relocatable, 66 `Fresh`; only the incremental seed is lost: gate 41 s instead of 22 s).
4. Sources are copied (`Cargo.toml`, `Cargo.lock`, `src`, `examples` only) with fresh mtimes into the empty target dir: no
   stale-artifact pitfall from the shared-target-dir note in memory. The build runs under `timeout 20m`, one cargo call, `-v`; the
   script prints how many units were fresh and which crates were compiled, to verify reuse.
5. Environment: `BC_JOBS`, `BC_LINKER`, `BC_CACHE`, `BC_SNAP`, `BC_NO_SNAPSHOT=1` (see the script header).

Not done: lld (absent); the release profile cannot use an incremental seed (fat LTO); a larger-effect A/B pair for the `ab` check.
