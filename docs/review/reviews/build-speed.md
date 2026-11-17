# Review of build-speed e35ef26e (Fable, bspeed-review)

Verdict: merge after fixes. The pipeline drops `-C target-cpu=native`, so its binaries are not the standard build.
(The reviewer ran `objdump -d | grep -c ymm` on five binaries on the login node, a few seconds; outside its read-only brief.)

## Findings
1. HIGH: target-cpu=native lost (build_cached.sh:57, :87). Tracked ppopt_rs/.cargo/config.toml sets rustflags = ["-C","target-cpu=native"]. Line 87 does not copy .cargo; line 57 exports an empty RUSTFLAGS, which overrides the config anyway. Evidence: ymm instruction counts 30,429 (plain release) and 32,978 (plain gate) vs 807 (bincache release), 1,424 (gate), 1,427 (ab). Every binary from the script is baseline x86-64; the ab-vs-release table, the 1.7-4.6% slowdown and "release 135 s" all describe non-native builds; the plain-vs-pipeline hash check compared two configurations (passed only because Rust does not contract floats). Fix: copy .cargo/, leave RUSTFLAGS unset unless a linker is chosen (then prepend the config flags), purge the bincache entries this script wrote, rerun the ab check and build-time table.
2. HIGH: bincache key incomplete (:36-40): lacks `rustc -vV`, effective RUSTFLAGS, .cargo/config.toml, BC_LINKER, CC. A native and non-native binary share a slot, so an A/B pair can mix them. Add all five. Covered: src, Cargo.toml, Cargo.lock, requested examples, examples/support, features (subdir).
3. MEDIUM: stale-artifact risk handled (sources copied with fresh mtimes :87; snapshot excludes rpopt fingerprints/artifacts :107; no path deps, no build.rs) but validation weak: the one-line change is to an unused function. Fixed seed path shared across versions; correctness rests on rustc's incremental engine; release has incremental off. Add: seed from A, build B (the boxlp revert already exists), compare region_hash and a test run against a BC_NO_SNAPSHOT=1 build of B.
4. MEDIUM: relative arguments break the re-exec (:77): after cd "$SRC" (:35), $0 and ORIG[0] re-resolve from the wrong dir. Use absolute "$SRC" and an absolute script path.
5. MEDIUM: bench/build/ is gitignored (.gitignore:19 `build/`), seven scripts force-added, new files silently untracked. Rename (e.g. bench/buildtools/) or add a negation.
6. LOW: concurrency: namespace bind-mount isolates jobs on one node; tar and binaries written by temp+rename but temp names use $$ on shared FS (:107, :122), two nodes can collide: use $SLURM_JOB_ID + hostname. Two calls in one job share $REAL (:72).
7. LOW: cluster rules pass; two 20-minute timeouts inside a 25-minute job (build_job.sbatch:2): a kill can leave .building and /tmp leftovers.
8. LOW: examples using env!("CARGO_MANIFEST_DIR") (io_bench, dp_bench, pl_*_bench) embed the deleted /tmp/$USER-rpbuild/src and will not find bench/problems by default.
9. LOW: wording: build_speed.md:85 "fit for deciding" -> "screening", merge decisions confirmed in release; Cargo.toml comment 23 vs 94 s vs note 32 vs 135 s; README ~4% vs Cargo.toml ~5%; snapshots are 247 to 371 MB, not 209 to 273.
10. Clean: no em dashes, no large files, deployed copies match by sha256, ab profile does not touch default builds.

## Usage rule (after the fixes)
1. Build only through `sbatch ~/rpopt/ci/build_job.sbatch <abs-src> <profile> <features|-> <examples>`, absolute paths, own -J name.
2. gate for tests and untimed checks; ab to screen A/B timing, both sides from the same script and profile.
3. Any number that is reported, merged on, or under 5%: confirm with release, with an A/A pair.
4. Never compare a build_cached binary with one built another way; if in doubt compare md5 and flags.
5. If a result looks odd, rebuild with BC_NO_SNAPSHOT=1 before trusting it.
