# Review of profile-update 8dd21779 (Fable, profupd-review), read only

Verdict: merge after fixes (wording only; no number is wrong against its source). About 90 numbers checked against the seven notes and Lean README 57 to 59. Tables 24, 26, 27, build census, chain-pays and satpath items match. Table 25 products right (1.206x0.704=0.849; 0.964x0.896=0.864; 0.989x0.926=0.916; 0.846x0.916=0.775; pd 1.290, 1.665, 1.307). 106 of 111 consistent with goal status 6 (105, six above 1) plus pop_081; above 1: pop_014, pop_059, pop_009, pop_021, pop_010. Setting-2 figures used where they exist. No em dashes; no overfull boxes, float-only pages or orphaned headings on pages 1, 3, 34 to 40.

Fix list (tex lines at 8dd21779):
1. L698, medium: "median over the 62 timed problems is 1.000 for every column" (source: A/A 1.000, T=3.667 1.000, T=4.5 0.999, T=6 0.999); "gains run from 3% to 30% where it fires on every build" (source: "on most problems where"; rand_t10_x5_m15 fires on every build and loses 1.8%, rand_t12_x5_m20 neutral 1.005).
2. L50, L797, L813, medium: "fix"/"fixed" for pop_081 overstates an untimed estimate; its base ratio 0.08 vs 0.07 ms is one rounding unit (goal status 6 line 29; end to end 1.03). Say estimated; add the rounding remark to the Table 25 caption (L719).
3. L414, medium: "Why a thin build costs more is not measured" followed by "Section 8.2 measures it": change to "was not measured in this profile", past tense.
4. L693 footnote a, low: "within about 2%" optimistic (setting 3 vs 2: 0.904 vs 0.896, 0.951 vs 0.926, 2.6%); write within about 3%, setting 2 equal or faster so not optimistic. Superscript in the L676 row only on 1.002 though all three POP values are setting 3.
5. L796, L817, low: "other masses problems 0.92 to 0.96" and masses4_N4 0.916 are setting-3 figures; say so.
6. L813, low: "each of the four builds" (old) vs "all three builds" (new); chain-skip note counts 3 builds (the initial region is not on the LP path).
7. L712-721 Table 25, low layout: floats to the top of page 36 and splits 8.2's first paragraph; 8.1 never cites it. Use [H] or [!b] after the chain-skip paragraph and cite it.
8. L745 Table 26 caption, cosmetic: "43% (29 + 13)" sums to 42 as printed; write "about 43% (190 + 87 of 648)".
9. L795, optional: "explained and partly fixed": rebuild-infeasible exits (40-56%) and failed starts untouched; "measured and partly fixed" safer, also L817 ("now explained").

Not checked: that no near-1 problem (pop_086 0.987) moves above 1; the note asserts 106 and was taken as given.
