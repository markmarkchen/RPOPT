# Review: sat-census (50ed796 on 1e25e48), Fable, 2026-11-17

Verdict: results sound and mergeable after three wording fixes in the note (applied at merge). Every headline number recomputed from `mplcp_sat_census_raw/{sets,ws}.txt` with an independent script; the counter code read against `mplcp.rs` at the commit. No solver run.

## Claim 3 (pop_059's walks are reason-1 multi-row refusals)
- pop_059: yes. 38 facets of class reason 1, 2,404,936 instructions = 17.73% of 13.56 M (16.68% from the refusal on), 0 reason-4. Shapes: 36 with two vanishing rows (34 two slack rows, 2 one slack plus one multiplier row), 2 with one vanishing row and no leaving candidate; flag false on 36, unavailable on 2; 6 emit something new.
- Attribution right: `census_reason!` is called only inside `rank1_inner`, which only `rank1_case2` calls, and the walk never re-enters it; `inner_begin` clears the reason per attempt and `facet_begin` resets the record per facet. 38 matches the small-search walk count.
- The other four shares recompute (26.95 / 18.80 / 14.41 / 11.36%), but the mechanism is mixed: reason 1 is `d1 == 0 || zrows.len() != 1 || pv.len() != 1 || pv[0] != zrows[0]` (`mplcp.rs:2219`). pop_072 (nt = 1): both facets a single vanishing row refused only for d1 == 0, no multi-row facet. pop_067 (nt = 1): one such facet and one (3,3,3). All 12 one-parameter problems: every rank-1 facet is reason 1. pop_045 (nt = 3): 17 of 23 two-row, 6 single-row with no leaving candidate carrying 1.11 M of 3.15 M. pop_031 (nt = 2): 2 two-row and 1 single-row in a 0.39 M solve.
- For the lever: a multi-row fix addresses pop_059 (36 of 38) and most of pop_045, not pop_067 or pop_072 (0.2-0.45 M instruction solves). 16.7% is the ceiling on pop_059, not the saving: the 6 new-emitting facets still need an enumeration.

## Findings (all applied at merge)
1. (medium) `mplcp_sat_census.md:118` read as if all of pop_045, pop_072, pop_067, pop_031 were multi-row: now states the three causes of reason 1 and the per-problem split.
2. (medium) `mplcp_sat_census.md:158` mixed two populations: like for like 2,544 of 494,535 (rank-1, all reason 4) or 2,610 of 498,001 (pre-scan); on the 163, 2 of 1,581,956 and 3 of 1,584,480. README line corrected the same way.
3. (low) `mplcp_sat_census.md:9` "refusal-and-walk facets or theta-scaled singles": now 2,544 reason 4 (1,313 flag true, 1,231 false), 65 reason 1 flag false (masses5_N3 theta:1e3), 1 never reaching rank-1 (masses3_N6 theta:1e3).
4. (low) "section 2.4 of the answer" should be "item 3 of the answer".
5. (low) pop_014 total 4.1% above callgrind (3.885 M vs 3.73 M); hooks inside the window are far too small to explain it, so cold-against-warm is plausible but unverified; pop_014's 2.04% carries that uncertainty.
6. No em dashes.

## Checks that passed
Claim 1 (1,581,956, 2 new, both masses4_N5 reason 4 flag false; classes 38,087 / 1,543,853 / 1 / 15; pre-scan 1,584,480 positive, 1,565,652 with the flag, 3 new; variants 2,610 over 14); claim 2 ceilings recompute, identical with and without the flag, 2-parameter problems 0.00%; claim 4 (152 facets on 10 problems, 0.556% pooled, decades 1e-8 and 1e-5); classification of every `Ok` return; facet windows include the walk, no nesting, census work excluded and subtracted; "new" applied consistently (an upper bound); caveats honest.
