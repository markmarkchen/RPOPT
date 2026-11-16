Fable review of ad94e05 (as relayed by the coordinator): MERGE AFTER NAMED FIXES.

C1 (code). On the `tve <= PTOL` branch of `adjacent` (mplcp.rs 2651-2661), release uses `pivot_part` whenever pp > MEASURE_NONZERO, while the lp_census build uses the full `pivot_measure`. So when pp <= 1e-3 < the full measure, release asks the rows and census does not, and E2 and the gate describe slightly different code. Fix: compute the full `pivot_measure` whenever pp <= MEASURE_RHO_MAX on that branch, the same in both builds. Update the stale comment at 2648-2650 ("above MEASURE_NONZERO a call with tve <= PTOL is nonzero"), and the line 2667 comment about the walk's leaf test.

D1. Change note :74 against :54: state from `diff_sets` and `diff_sets2` which round first contains the stray [1,4,13,55,58], and cite task #89 for "a kind main already emits".

D2. In the README's F3 paragraph, "sent as a toggle to a dependent set, refused and claimed" overstates the census. Say instead: 46/604/43 candidates emitted, 2/0/2 already known; the F3 change altered no set, so no lost region is shown.

D3. README summary sentence: masses3_N7 0.980 is a gain, and pop_005 and pop_091 are about 1.01. Make it match the table. MAP `RHO_WIDE` row and the `MEASURE_RHO_MAX` doc comment (2406): name `adjacent` as well as rank-1.

R1: `tve <= PTOL` is absolute, so a row scaled by 1e6 can still toggle on noise.
R2: the walk's P and leaf tests accept noise entries above MEASURE_NONZERO without rho, so a refused forced call can reach the dependent A+{c} again.
R1 and R2 are follow-ups for the layer-1 work and need no change here.

Re-gate after C1, serial: sets on the 157 problems against main 2b2412f; the suite (`ci_build.sh r3v3c full`); paired timing on masses4_N5, masses3_N6, masses5_N4, masses3_N7 and pop_005, with an A/A pair; update the numbers in the docs.
