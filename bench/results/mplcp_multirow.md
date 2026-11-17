# Multi-row reason-1 facets in mplcp: characterisation and a stage-1 closure that skips nothing (branch `multirow`, base main `8e3a898`)

The code is kept on tag `multirow-1dbc3b4` (branch `multirow` at 1dbc3b4) and is not on main.

Result: **the bar is missed, and the design that would meet it is not built.** The multi-row facets were characterised on the problems where they matter (section 1). A first exact replacement of the walk, "skip when every candidate set `A - S + U` is already in Seen" (`MPLCP_MULTIROW`, default 0), is complete by the existing Lean result (section 2) but skips 0 of 36 facets on pop_059 and 0 of 17 on pop_045 (section 3), because a third of the candidates are sets that are not regions and are therefore never in Seen. No timing was run: a switch that changes nothing has no effect to time. Stage 2 (an exact test per unknown candidate) is described in section 4 with its cost; I did not build it because its cost per facet is about the walk's, not far below it.

Measurement setup: serial 1-CPU release tasks on Negishi (AMD EPYC 7763), `--exclude=a420`, `--mem=1900M`, builds one at a time (singleton `rp_build`). Builds: `multirow_dump` feature (dump) and the plain release build; scripts and manifests in `bench/multirow/`; raw data in `bench/results/mplcp_multirow_raw/`.

## 1. The multi-row facets

Which problems have them (`MRDUMP` lines, one per facet that reaches the walk with two or more vanishing rows; the 13 problems whose reason-1 share is above 2.5% in `mplcp_sat_census.md`, plus masses3_N5 for the multiplier kind):

| problem | multi-row facets | vanishing rows (slack, multiplier) | facets whose walk returned a set not in Seen |
|---|--:|---|--:|
| pop_059 | 36 | 34 x (2,0), 2 x (1,1) | 6 |
| pop_045 | 17 | 11 x (2,0), 6 x (1,1) | 4 |
| pop_031 | 2 | 1 x (2,0), 1 x (1,1) | 0 |
| pop_029 | 2 | 2 x (2,0) | 0 |
| masses3_N5 | 105 | 26 x (0,3), 47 x (0,2), 21 x (0,4), 11 x (0,5) | 32 |
| pop_003, 026, 034, 038, 042, 052, 064, 089, 100 | 0 | none: their reason-1 walks are the single-row causes (no leaving candidate, or nt = 1), out of scope | |

(The `MRDUMP` lines of pop_059 come in identical pairs; the sat census counts 38 walks on pop_059, 36 multi-row and 2 single-row, so the pairs are separate facets of different regions with the same active set and rows, or the facet seen from the two regions.)

What the walk returns, as the set difference against the active set A (plus = rows added, from the vanishing slack rows; minus = rows dropped from A), K = already in Seen, N = not in Seen:

| problem | (plus, minus) | K | N |
|---|---|--:|--:|
| pop_059 | (1,0) | 4 | 0 |
| | (1,1) | 21 | 6 |
| | (2,2) | 4 | 2 |
| pop_045 | (1,0) | 2 | 2 |
| | (1,1) | 13 | 4 |
| | (2,2) | 3 | 6 |
| masses3_N5 (multiplier rows only) | (0,2) | 3 | 12 |
| | (0,3) | 20 | 15 |
| | (0,4) | 15 | 2 |
| | (0,5) | 35 | 3 |

Every returned set on every problem has plus inside the vanishing slack rows and minus inside A (the column `inC` of the analysis, 100%): the walk never leaves the candidate family of section 2. Nothing is ever returned with a pure removal on the slack-vanishing facets of pop_059 or pop_045: the neighbours are A + c - j, or A + c1 + c2 - j - k (both vanishing rows enter, two rows leave), or A + c on the (1,1) facets.

Kinds of the vanishing rows. pop_059: 34 facets with two vanishing slack rows (both with a negative rate, so both are leaving candidates and both would become violated across the facet), 2 with one slack and one multiplier row. pop_045: 11 with two slack rows, 6 with one slack and one multiplier row (on those the slack row's rate is about 1e-13, a row parallel to the facet, and the multiplier row is the only leaving candidate). masses3_N5: only multiplier rows, 2 to 5 of them.

Why rank-1 cannot decide them. `rank1_case2` handles one vanishing slack row c with a zero pivot: a_c = sum mu_j a_j, and across the facet z_c rises while the multipliers move as lambda_j - mu_j z_c, so the neighbour is A + c - j for the unique argmin of lambda_j / mu_j, which gives one explicit family of pairwise cuts. With two vanishing slack rows c1 and c2 (both in the span of A in these saturated regions, |A| = nx = 2 on pop_059) the facet is a degenerate vertex with four tight rows in R^2; across the facet two variables rise together, and the neighbour is the solution of a 2-row local LCP whose answer changes along the facet, so there is no single argmin and no unique member family; the check `zrows.len() != 1 || pv.len() != 1 || pv[0] != zrows[0]` in `rank1_inner` refuses them at the first line (reason 1). On the multiplier-only facets (masses3_N5) the vanishing multipliers make A itself degenerate and the neighbours are A with a subset of Z removed.

## 2. The closure and its completeness

`multirow_known` (stage 1): with T the vanishing slack rows (not in A), enumerate every `A' = A - S + U` with S a subset of A, U a subset of T, not A itself, and `|A'| <= nx` (a set of more than nx rows is dependent: the builder refuses it, `Refusal::Singular`). If every such A' is in Seen, return no neighbours.

Completeness: every region meeting the relative interior of the facet has `A' \ A` inside T and A' inside A + T (Lean `basis_change_in_Z`, finding 28 of the Lean README). The rows of A that leave need not lie in Z when the tight rows are dependent, which is the case at all of these facets, so S ranges over all of A. Hence the list contains every region across the facet, and if it is all known the walk could add nothing. The argument and its premises (decided vanishing set, no equality rows, `arows` present, `|A| + |T| <= 12`) are in `docs/review/changes/multirow.md`. The audit mode (`MPLCP_MULTIROW=2`) runs the walk beside the test and counts any returned set that is not known (`MRVIOL`): 0 on all 14 pilot problems. The audit cannot find a violation where the test never fires, so it proved nothing beyond the 0 skips below.

## 3. Result of stage 1

Pilot (14 problems above, `MPLCP_MULTIROW=1` against the audit mode 2; the audit's sets are the baseline's because the walk still runs): sorted region sets identical on all 14. `MRSTATS` [offered, skipped, refused for size, some candidate unknown, violations, probes after skip, candidates looked up]:

| problem | offered | skipped | some candidate unknown | candidates looked up (stop at the first unknown) |
|---|--:|--:|--:|--:|
| pop_059 | 36 | 0 | 36 | 93 |
| pop_045 | 17 | 0 | 17 | 19 |
| pop_031 | 2 | 0 | 2 | 3 |
| pop_029 | 2 | 0 | 2 | 2 |

Full scan of every candidate (mode 3: all candidates counted, known against unknown, by (|S|, |U|)), per problem:

| problem | candidates | known | unknown | unknown by (|S|,|U|) |
|---|--:|--:|--:|---|
| pop_059 | 336 | 226 | 110 (33%, 3.1 per facet) | (0,1) 4, (1,0) 12, (1,1) 62, (2,0) 2, (2,1) 20, (2,2) 10 |
| pop_045 | 692 | 109 | 583 (84%) | (0,1) 6, (1,0) 48, (1,1) 76, (1,2) 8, (2,0) 72, (2,1) 131, (2,2) 46, (3,x) 196 |
| pop_031 | 4 | 1 | 3 | (0,1) 2, (1,1) 1 |
| pop_029 | 252 | 14 | 238 (94%) | (3,x) 120, (2,x) 76, (1,x) 38, (0,1) 4 |

(The class columns of `MRSTATS` are in `mplcp_multirow_raw/mrstats_full_scan.txt`, slots 8 to 23 known and 24 to 39 unknown, index = 4 min(|S|,3) + min(|U|,3).)

So stage 1 fires on no facet, and not because of a few stray sets: on pop_059 the unknown candidates include 62 of class (1,1), which is the family A + c - j that the walk's own N results come from. A set that was never generated by any facet is not in Seen, and a candidate that is not a region is exactly such a set. The Seen filter cannot separate "not a region" from "a region not yet found".

The 5,751 multiplier-only facets of the masses family (sat census, 0.05% of all solves) are not helped either: with `|A|` of 5 to 15 the candidate list is 2^|A| subsets under the nx cap.

## 4. What a stage 2 needs, and why it was not built

To skip, every unknown candidate A' must be proved not a region across the facet F. Necessary conditions that use only the law of A on F (all exact arithmetic facts, proofs not yet written, statement in `docs/review/changes/multirow.md`):

1. `|A'| < rank(A)`: the multipliers of A on F would have to lie in a proper subspace on an open piece of F, hence identically; test the coefficient matrix (I - P_{A'}) B_A [l0, L] for zero (scale-free tolerance). Kills the class (2,0), (1,0), (0,1) candidates that are lower-rank.
2. `|A'| = rank`: mu_{A'}(theta) = M_{A'} lambda_A(theta) >= 0 must have a point in F: a polytope of the same kind as the member test of `rank1_members_flat` (facet polytope plus |A'| cuts; witness, two-row test, DAQP, LP).
3. Independence of A' (Gram elimination of at most nx rows).

Condition 2 is necessary for validity at a point of F but not for being the region just across: several bases are valid at the same point of F at a degenerate vertex (the cones of the pairs overlap), and the one across is picked by the lexicographic rule, which needs the first-order change across F under the law of A' (a KKT solve per candidate). Without that, the unknown candidates of class (1,1) and (2,2) that are valid at some point of F stay unknown and the facet still goes to the walk. With it, a facet costs about one KKT solve and one polytope test per unknown candidate, 3.1 per facet on pop_059, which is the 16 k instruction per member of the rank-1 path times 3 or more, against 63 k for a walk: no clear gain, and the 6 facets with something new still pay the builds.

A cheaper route to the same effect is not an enumeration but a memo of the verdict "A' is not a region" per set, recorded in Seen as Rejected: it is a property of the set, not of the facet. It needs a facet-independent test of non-regionhood (the build itself does it, at the build's cost, and the sets so built would enter the region exploration in an order different from main's, so the lexicographic argument would have to be redone). This is the reopening direction.

## 5. What was not done

* No paired timing and no 157 + 20/30 / 50 walk-variant gate: stage 1 skips nothing, so the gate would compare main with main.
* Stage 2 and the Lean statement for it.
* Single-row reason-1 facets (pop_045: 6 facets with 1.11 M of 3.15 M instructions; nt = 1 problems) are out of scope here.

## 6. Files

`src/algorithms/mplcp.rs`, `examples/region_hash.rs`, `Cargo.toml` (feature `multirow_dump`), `bench/multirow/`, `bench/results/mplcp_multirow_raw/` (`*.mrdump.txt`, `mrstats_*.txt`), `docs/review/changes/multirow.md`.
