# Build speed on Negishi: profile `ab`, dependency snapshot, linkers

Task build-speed, 2026-11-17. Source: main 015fb007 (`ppopt_rs/`). Rust 1.92 on the nodes (x86, AMD EPYC 7763).
Scripts: `ppopt_rs/bench/buildtools/` (`build_cached.sh`, `build_job.sbatch`, `bs_measure.sh`, `ab_task.py`, `ab_check.sbatch`,
`val_task.sbatch`, `seed_task.sbatch`, `ymm_task.sbatch`, `plain_build.sbatch`). Raw logs and `cargo --timings` pages:
`~/rpopt/build-speed/{logs,out}` on Negishi. Review of the first version: `docs/review/reviews/build-speed.md`; its findings
are fixed in this version, and every number below was measured again with the fixed script (`-C target-cpu=native` kept).

The first version lost `-C target-cpu=native`: it copied no `.cargo/` and exported an empty `RUSTFLAGS`, which overrides the
config, so its binaries were baseline x86-64 (about 800 to 1,400 `ymm` instructions, against about 30,000 in a plain build).
The binary cache and the snapshots it wrote were purged (7 cache entries, 3 snapshot tarballs), and the numbers of the first
version are replaced by the ones here.

## Result in one table

Wall seconds of one build job (8 CPUs, node-local directory, `alg_time` and `region_hash` built in one cargo call, native).
"Cold" is the first job for a profile: it compiles the dependencies and the lib, and writes the snapshot. "One-line change"
appends one unused public function to `src/algorithms/mplcp.rs` and builds from the snapshot. "Revert B" builds the source
with the three boxlp commits reverted from the same snapshot (a different, larger change). Nodes carried 45 to 100 other
busy cores, and my own jobs shared node a012, so read each entry as +-20%.

| Profile | Plain cargo, cold | Pipeline, cold (writes snapshot) | Pipeline, one-line change | Pipeline, revert B |
|---|---|---|---|---|
| `gate` (no LTO) | 58 | 56 | **23** | 28 |
| `ab` (thin LTO) | 65 | 67 | **32** | 38 |
| `release` (fat LTO) | 150 | 146 | 133 | 129 |

- Plain cargo is what every job paid before (node-local `/tmp`, nothing to reuse). With the snapshot the dependencies are
  extracted in 0 to 1 s and only the `rpopt` crate compiles (`cargo build -v`: 66 `Fresh`, one `Compiling`).
- The first build of a profile costs the same as a plain build (snapshot written inside it: gate 54 s, ab 40 s, release 91 s).
  Snapshots are 353 MB (gate), 225 MB (ab) and 209 MB (release) on `/scratch/negishi/hsuhsing/depcache`.
- `release` gains almost nothing (fat LTO of every example, no incremental state): 133 s against 146 s. `gate` and `ab` gain
  about 2x.
- Without the snapshot (`BC_NO_SNAPSHOT=1`) a gate build took 55 s, as expected (67 crates compiled).
- Earlier figures in memory (gate 3.2 s after a one-file change, 42 s cold) are not reproduced: a gate rebuild here costs
  23 to 28 s because the changed module's codegen units are recompiled.
- A binary already in the binary cache costs 0 s (`bincache hit`).

## Native flags are kept

`objdump -d <binary> | grep -c ymm`, run in a job (`ymm_task.sbatch`), on the pipeline binaries and on plain cargo binaries
of the same source:

| Binary | `ymm` instructions |
|---|---|
| gate, pipeline | 32,231 |
| gate, plain cargo | 32,231 |
| ab, pipeline | 33,822 |
| release, pipeline | 29,569 |
| release, plain cargo | 29,569 |

The pipeline and plain cargo agree exactly, so the pipeline compiles the same code as a plain release build. (The first
version had 807, 1,424 and 1,427.) The rustc command line of the snapshot job shows `-C target-cpu=native`.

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
(This table is from the first round, built with plain cargo in a directory that kept `.cargo/`, so it was native.)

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

  Differences are within the load noise (other runs of gate/default gave 73.5 and 30.8 at load 100). Caveat found in the
  review: the gold and mold rows set `RUSTFLAGS`, which replaced the config's `target-cpu=native`, so they were built
  without it and are only indicative; `bs_measure.sh` now prepends the native flag, and they were not re-measured. The
  script keeps the system linker; `BC_LINKER=mold|gold` switches (config flags first, then the linker flag, and a separate
  snapshot and cache key).

## Profile `ab` against `release`: does the A/B ratio carry over?

`ab` = `release` with `lto = "thin"`, `codegen-units = 16`, `incremental = true`. An A/B experiment builds both source
versions with `ab`; the absolute slowdown of thin LTO should cancel in the ratio. Check (1-CPU tasks, `--mem=1G`, array
46129273, one task per (profile, problem, alternation); each task runs `alg_time mplcp` of binary A, A again ("A2") and B,
in an order shuffled per task; 5 alternations; `RAYON_NUM_THREADS=1`; the five alternations of a problem ran on different
nodes with 45 to 76 other busy cores):

- A = main 015fb007, B = main with the three boxlp commits 706c90b7, 74dc54e0, 6bba588a reverted (the branch-free
  loops of the revised simplex), so B/A is a known small effect, A2/A is the A/A noise.
- Both pairs come from `build_cached.sh` with the same profile (`release` and `ab`), native.

| Problem (regions, A time in release) | A/A release | A/A ab | B/A release | B/A ab |
|---|---|---|---|---|
| pop_009 (63, 1.8 ms) | 0.996 (0.985 to 1.008) | 0.995 (0.983 to 1.000) | 1.008 (0.997 to 1.055) | 0.998 (0.980 to 1.006) |
| masses3_N3 (955, 153 ms) | 1.002 (0.998 to 1.029) | 0.998 (0.987 to 1.024) | 1.035 (1.020 to 1.054) | 1.043 (1.041 to 1.050) |
| masses4_N3 (2954, 1.34 s) | 0.997 (0.995 to 1.020) | 1.001 (0.961 to 1.034) | 1.043 (1.038 to 1.052) | 1.049 (1.039 to 1.065) |

Medians over 5 alternations, range in parentheses. The ratio under `ab` agrees with `release` to 0.6 to 1.0 percentage
points on the two problems with an effect (1.043 against 1.035, 1.049 against 1.043) and on the one without (0.998
against 1.008), inside the A/A spread of the same tasks.

Absolute slowdown of `ab` against native `release` (A time, median of 5 tasks): 1.018 (pop_009), 1.067 (masses3_N3), 1.032
(masses4_N3), about 4% on average (the medians come from different nodes, so +-3%). This is the only place the slowdown is
stated; it cancels in the ratio of two builds of the same profile.

Use: `ab` screens an A/B experiment whose effect exceeds about 2%. Merge decisions, smaller effects, and every headline
or absolute number are confirmed in `release`, with an A/A pair. Only one known effect (3 to 5%) was available: an effect
of 10% or more is not covered by this check.

## Equality of the binaries and the incremental seed

1. Plain cargo against the pipeline, same source (`ymm` table above): identical instruction counts for gate and release.
2. The seed test (review finding 3). The snapshot was written by the cold build of A (main), which leaves A's incremental
   state in it. Build B (the boxlp revert, a different source) from that snapshot with the pipeline, and build B again with
   `BC_NO_SNAPSHOT=1` (separate binary cache, nothing reused; gate profile). `region_hash mplcp` on pop_004, pop_009,
   pop_014, masses3_N2, masses3_N3 (array 46129303, 1 CPU each): all five hash lines identical (regions 247, 63, 19, 169, 955),
   and `alg_time` regions identical too. Not done: a test binary run; the script builds examples only, and the example runs
   stand in for it.

## How `build_cached.sh` works and its pitfalls

`bash ~/rpopt/ci/build_cached.sh <abs-src-dir> <profile> <features|-> <example>...` inside an sbatch job; prints one cache
path per example. `sbatch ~/rpopt/ci/build_job.sbatch <abs-src-dir> <profile> <features|-> <example>...` is the 8-CPU job
wrapper (job name `rp_build`, no singleton, `--exclude=a420`, 6 GB, 40 minutes; override the name with `sbatch -J`).

1. Binary cache `~/rpopt/bincache/src-<12 of src and Cargo.toml>-lock-<8>-ex-<12 of the requested examples and
   examples/support>-env-<12 of rustc -vV, the effective RUSTFLAGS, .cargo/config.toml, BC_LINKER and CC>/<profile>[+features]/<example>`.
   The key is a content hash (no git needed); all requested binaries present means exit at once. Older keys (without
   `-env-`) are not recognised and are never mixed with new ones.
2. Snapshot key = Cargo.lock, `rustc -vV`, profile, the `[dependencies]`, `[profile.<profile>]` and `[profile.release]`
   tables of Cargo.toml, the effective RUSTFLAGS, CC. The rpopt features are not in the key (the one optional dependency,
   mimalloc, is built with the defaults). Missing snapshot: the first job compiles dependencies and the rpopt lib, saves the
   target dir without the rpopt crate's own artifacts, keeps its incremental state, and goes on to build; other jobs wait
   up to 10 min for it (stale `.building` markers older than 30 min are removed). Delete `depcache/<profile>-*.tar` to
   refresh the incremental seed after the sources have drifted far from the first requester's.
3. Flags: `.cargo/config.toml` (`-C target-cpu=native`) is copied with the sources and `RUSTFLAGS` is left alone, because an
   exported `RUSTFLAGS` replaces the config. With `BC_LINKER=mold|gold` the config flags are prepended to the linker flag.
   `CC` is fixed to `gcc` (the login shell's `mpicc` is not on the nodes).
4. Fixed path: absolute paths enter cargo's fingerprints and rustc's incremental state, and `/tmp` is shared by the jobs
   on a node, so the job's private directory is bind-mounted at `/tmp/$USER-rpbuild` inside its own user and mount
   namespace (`unshare -Urm`, which Negishi allows). Without it the script builds in the private directory (dependencies
   still reuse; only the incremental seed is lost: gate about 41 s instead of 22 s). The source directory and the script
   path are made absolute before the `cd` and the re-exec, so relative arguments work.
5. Sources are copied (`Cargo.toml`, `Cargo.lock`, `src`, `examples`, `.cargo`) with fresh mtimes into the empty target
   dir: no stale-artifact pitfall from the shared-target-dir note in memory. The private directory is made by `mktemp`
   (job id plus a random suffix), and the temp files on the shared file system carry the job id and host, so two calls in
   one job or two nodes cannot collide. Both cargo calls run under `timeout 12m`, and with the 10-minute snapshot wait the
   total stays below the 40-minute job limit; traps remove the private directory and `.building` on exit.
6. Environment: `BC_JOBS`, `BC_LINKER`, `BC_CACHE`, `BC_SNAP`, `BC_NO_SNAPSHOT=1`, `BC_CC` (see the script header).
7. Examples that embed `env!("CARGO_MANIFEST_DIR")` (`io_bench`, `dp_bench`, `pl_wnn_bench`, `pl_sequence_bench`,
   `pl_tie_bench`, `pl_dim_sweep`) look for `bench/` under the build's source path, `/tmp/$USER-rpbuild/src`, which is gone
   after the job. Run them from a checkout with plain cargo, or give them the problem path where they take one; do not
   expect a cached binary to find `bench/problems`.

Not done: lld (absent); the release profile cannot use an incremental seed (fat LTO); a larger-effect A/B pair for the
`ab` check; the gold and mold timings with the native flag; a test binary (not an example) through the seed test.
