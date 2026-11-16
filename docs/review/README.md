# Reviewing an mplcp or mplp_lex change

Files here:

- `MAP.md`: map of the solver code (pipeline, invariants, tolerances, switches, census hooks, Lean links, review concerns).
- `changes/<branch>.md`: one note per implementer branch, written by the implementer.

## How to review

1. Read `MAP.md`. Find the stages your change touches (section 1), the invariants it relies on (section 2) and
   the review concerns that apply (section 7). Do not read the whole of `mplcp.rs`.
2. Read `changes/<branch>.md`.
3. Read the diff (`git diff main...<branch>`), starting from the diff map in the note.
4. Check the claims against the code and the Lean model. A skip needs a theorem or a stated hypothesis; a tolerance
   needs a scale and a place in the MAP table.
5. Report findings to the implementer and `team-lead`: what is wrong, where, and what evidence you used.

## What implementers write

- **Update the MAP sections you touch** in the same branch: pipeline rows, invariants, constants (value, meaning, where
  used), switches (default, effect), census codes, Lean links. Line numbers may be approximate; keep names exact.
  Mark what you did not verify as "unverified".
- **A change note** `changes/<branch>.md`, at most about 120 lines, with these sections:
  1. **Purpose**: what the change does and why, with the measured effect.
  2. **Diff map**: files, functions and approximate lines changed, and which MAP stages they belong to.
  3. **Why it is sound**: the invariant or theorem it rests on, new tolerances with their scale, what the Lean model covers
     and what it does not.
  4. **Conflict resolution**: overlaps with other branches or merged changes and how they were resolved.
  5. **Gate results**: the gate runs (sets compared, region counts, timing, tests), with the run identifiers.
  6. **Risks and open questions**: what a reviewer should attack first.

No em dashes. Keep tables and short lines.
