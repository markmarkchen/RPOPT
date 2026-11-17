# Review of masses-profile 1612f8a3 (Fable, masses-review), read only

Verdict: merge after named fixes. Instrumentation sound; tables reproduce from mplcp_masses_profile_raw/log/. Three statements in the Answer say more than the data.

## Fix before merge
1. Thin-build ratio misstated (mplcp_masses_profile.md:8). Against the stated reference (radius 1e-4 to 1e-2) the ratio is 2.24 (masses5_N3), 2.35 (masses4_N3), 2.39 (masses4_N4), 1.8 to 2.1 on the smaller problems; 2.9 only against radius >= 1e-2 (2.84 to 2.87). Write "2.2 to 2.4 times a region of radius 1e-4 to 1e-2 (2.8 to 2.9 against radius >= 1e-2)". Measured from the per-build log of one solve; 6a agrees (1124 us).
2. "The whole gap" overstates masses5_N3 (:7). 3264/3109 = 1.05, 7939/8152 = 0.97, masses4_N3 0.98; on masses5_N3 155 ms of the 2446 ms gap remains, so missed regions explain 94% there and more than all of it on the other two. 6% to 9% of missed regions are not thin (up to 7e-6): thin missed is 2130 of 2291 ms. Thin does not mean missed: parametric_daqp finds 612 of the 2224 thin regions on masses5_N3. Say "the regions it does not find (mostly thin) account for the gap"; label 1.05/0.97 as estimates from one logged solve at the point of use.
3. Claim 3 contradicts its table (:9 vs :616-617). The +631 ms "search" row is classes 1 to 4 only; failed builds (5a, 412 ms) sit on the builds side inside the -644 ms. Drop "plus failed builds" from the search sentence; say the build win is mostly combinatorial's none-returned builds (c6 741 ms vs 5a 412 ms; successful builds differ by -316 ms).
4. Combinatorial is also a different output (:33): 5077 regions vs mplcp's 5273 on masses5_N3, 16078 vs 16342 on masses4_N4. At about 1.3 ms per thin region, 196 regions are about 250 ms, more than the -45 ms net. Add to Limits and qualify the 0.992.

## Minor
5. Default path not literally untouched (src/algorithms/mod.rs): combinatorial -> combinatorial_impl split, `let _has_wit`, `let built` outside the feature gate; semantically identical. Gate them or soften "unchanged" at :3.
6. c1 row not comparable across problems (:459): masses4_N4 (>64 rows) takes the general path where enumeration is charged per depth level (8 items, 46 ms each); the mask path charges per child. Footnote or blank the per-item columns.
7. Backwards-counter guard blind spot (src/degprof.rs:24): charging 0 hides no time (ms from cycles), only instructions lose the interval; a stale-high read inflates an interval undetected; glitches persist under taskset (2, 3, 7 intervals on masses4_N4). Log glitch magnitude and assert class sum within total. Not blocking (callgrind agrees within 1%).
8. Unmeasured cause stated as fact (:26, :31): "thin regions need more of it" and the box-chain explanation are conjecture; thin active sets slightly larger (2.87 vs 2.74 on masses5_N3). Mark as conjecture.
9. L1 is an excess over a chosen reference, not a strict bound (:881); reproduces 2224 x (1124 - 501) us = 1385 ms.

## Checked and sound
- Thin split: radius is the built region's cheb_radius (mplcp.rs:7238), no missing values, none below 1e-8.
- Set comparison reproduced exactly (662 / 1769 / 3997 missed).
