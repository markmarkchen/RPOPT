# Review of masses-thin-split 82609918 (Fable, thinsplit-review), read only

Verdict: merge after the report wording fixes below. The code is safe, the tables match the raw data, and the completeness claim holds with caveats the text should state.

## Default-path safety
No gate or CI run is needed.
- Every `src` change sits inside `#[cfg(feature = "degen_profile")]` blocks, and `degprof` itself is gated at `lib.rs:20`.
- `_d_built` in `pdaqp.rs` was already there and already gated.
- No default-path signature, struct or statement changes.
- `thin_check` mode d is example-only (`required-features = ["radius_split"]`) and uses the public API.

## Measurement
The method is sound.
- Attribution: cycles are taken with `since(_d_b)` before the radius LP, so the timed span excludes it. Class times reuse the old plain-time shares and only the thin/class cycle ratio is new, so overhead outside the span cannot bias one solver.
- Radius: `parametric_daqp` and `combinatorial` both use `cr.chebyshev()` on the returned rows; `mplcp` uses its build radius. The note's "median ratio 1.0" on common sets was not recomputed.
- Tables: masses5_N3 reproduces from `split.json` (2500.5/1918.4, 622.9/2268.6, 2301.9/2432.7; shares 45.0/20.0/41.1%; 1018/1136/1124 us). The three large problems' counts reproduce from `qp2/*.jsonl` (35/131/120 confirmed, 2/2/3 covered, 26/63/149 unconfirmed).

## Completeness
`combinatorial` is incomplete on masses4_N3, masses5_N3 and masses4_N4 by the criterion in `mplcp_thin_check.md` (radius > 1e-8, uncovered at 1e-9, QP confirms).
- Strength: all 286 confirmations are active-set equality; the "same x" branch never fired. Loose and strict cover agree everywhere.
- Weaker than task #127 in one way: radii are the builder's, with no exact-rational recheck. 239 of 286 have radius > 2e-8 (median 5e-8), so the builder's ~1 to 3% error cannot move them. One masses4_N4 region (8.87e-9) fails the criterion.
- Where they are: 63/63, 187/194 and 256/272 centres lie at |theta_i| = 4 - r. The gap is a strip 2e-8 to 8e-7 wide against the Theta box face, which also explains the "QP none" verdicts.
- Cover test: a neighbour sharing the facet misses the centre by about r >= 1e-8 > 1e-9, so "uncovered" only excludes duplicates.
- Law mismatch: with equal active sets, the region law and QP x differ by more than 1e-6 in 27/35, 32/131 and 105/120 cases (15 above 1e-4 on masses4_N4, max 1.9e-2). Confirmation rests on the active set alone; mplcp's law on these slivers is ill-conditioned (belongs with task #89).
- Reverse region: radius 1.03e-8, xdiff 1.85e-3; within builder error of the threshold, so it is not evidence that mplcp is incomplete.

## Findings
1. Medium, `mplcp_profile.tex` ~l.412: "about half ... are real" should read "286 of 531 are QP-confirmed (builder radius, no exact recheck)"; add that nearly all lie against a face of the parameter box, in a strip under 1e-6 wide.
2. Medium, same paragraph: "1 of them confirmed" should add the radius 1.03e-8 (at the threshold) and the law difference 2e-3.
3. Low, ~l.383: "The zero-pivot facets 8% to 16%, ..." has lost its verb.
4. Low, ~l.383: "costs the same" should be "costs about the same (within 12%)".
5. Low, `mplcp_masses_thin_split.md` Checks: Table 1's "other ms" does not hold parametric_daqp's failed builds (2268.6 excludes the 73.4); only the report's 75.3% includes them.

## Layout
Pages 11 to 13 render cleanly: no em dashes, `pdfimages -list` empty, Table 6 and Figure 6 legible. Table 7 opens p13, split from its paragraph on p12; that was already so.
