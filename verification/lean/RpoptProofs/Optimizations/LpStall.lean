/-
lp-stall (merged at 13aff10; lines at 13aff10): the stall rule of the revised simplex
(`src/solver/lp_rev.rs`: `Stall` 396-417, `iterate` 442-597, `run` 781-928) and the retry without
it (`src/solver/lp_core.rs`: `solve_from_inner` 961-1003, `retry_without_stall` 1053-1076).

The model. One phase of the revised simplex is a deterministic iteration on a state `S`: the
optimal exits (`pre`: the phase-1 test `obj <= 1e-13`, 457-458, and no entering column, 496-497),
then the ratio test (`post`: an unbounded exit, 538 and 573, or the pivot, 591). The stall rule
is a bookkeeping `R` updated from the state (`rstep`: `stall.step(objective(st, ..), k)`, 463); it
never writes the state. Its verdict is acted on after the optimal exits (499-504), before the ratio
test. `revRun` is `run`: phase 1, the dual-infeasibility exit, phase 2 (each phase with a fresh
`Stall::new()` and its own `max_iter`), or the zero-objective loop, where the rule is off
(`stall_k = 0` when `DEGEN`, 447). `branchLP` is `solve_from_inner`; `mainLP` is the same function
before lp-stall.

* (a) `runWith_prefix`, `rev_prefix`, `rev_done_eq`: with the rule, a phase and a whole revised run
  end `Stalled` or exactly as without it. `runWith_off`, `rev_off_ne_stalled`: with the rule off
  (`NO_STALL`, or `k = 0`) the run is the old one and never `Stalled`. `optimal_exit_kept`: an
  iteration that takes an optimal exit keeps it whatever the rule says (the placement of the check).
  `early_check_diverts`: a check before the optimal exit would divert an LP that is optimal at that
  iteration. `unbounded_exit_diverted`: the code's placement still diverts an LP whose
  infeasibility ray is found at the stall iteration.
* `stall_since`, `stall_fires_at_k`: after an improvement, the `j`-th iteration without one has
  `since = j` and stalls exactly from `j = k` (the gap is `K`, not `K + 1`).
* (b) `branch_undec_eq`, `branch_undec_main_undec`: an Undecided branch answer is main's answer.
* (c) `branch_main_or_tab`, `branch_ne_main_iff`, `branch_sound`, `branch_infeasible_sound`: every
  branch answer is main's or the tableau's; they differ only when the rule fired, the tableau
  decided, and main's revised run had finished with another answer. A decided tableau answer is
  checked by the tableau's own acceptance; for Infeasible that is `farkas_accept`, so
  `farkas_retry_exact` (finding 42, on finding 39's box) applies unchanged.
  `plateau_marginal_case`: the second review's case (main ends Undecided on the revised path, the
  branch's tableau decides) is the `tab` alternative of (c), and (b) does not apply to it.
* (d) `branch_runs_le_three`, `retry_not_stalled`: at most three runs, and the retry cannot stall.
-/
import RpoptProofs.Foundations.FarkasRefine

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace LpStall

/-! ### One phase -/

/-- One iteration of `iterate`: the optimal exits, then the ratio test (an exit or the next state). -/
structure Iter (S O : Type*) where
  pre : S → Option O
  post : S → O ⊕ S

/-- How a phase ends: an exit, the iteration limit (`Out::IterLimit`), or the stall rule. -/
inductive Res (O : Type*)
  | out (o : O)
  | limit
  | stalled
  deriving DecidableEq

variable {S O R A : Type*}

/-- A phase without the rule (main), with `n` iterations of budget (`max_iter`, 819). -/
def runNo (it : Iter S O) : ℕ → S → Res O
  | 0, _ => .limit
  | n + 1, s =>
    match it.pre s with
    | some o => .out o
    | none =>
      match it.post s with
      | .inl o => .out o
      | .inr s' => runNo it n s'

/-- A phase with the rule: the verdict of `rstep` is acted on after the optimal exits. -/
def runWith (it : Iter S O) (rstep : R → S → R × Bool) : ℕ → R → S → Res O
  | 0, _, _ => .limit
  | n + 1, r, s =>
    match it.pre s with
    | some o => .out o
    | none =>
      if (rstep r s).2 then .stalled
      else
        match it.post s with
        | .inl o => .out o
        | .inr s' => runWith it rstep n (rstep r s).1 s'

/-- **(a) The prefix lemma, per phase.** The rule only reads the state, so the run with it follows
the run without it until it fires: it ends `Stalled` or exactly as the run without it. -/
theorem runWith_prefix (it : Iter S O) (rstep : R → S → R × Bool) (n : ℕ) (r : R) (s : S) :
    runWith it rstep n r s = .stalled ∨ runWith it rstep n r s = runNo it n s := by
  induction n generalizing r s with
  | zero => right; rfl
  | succ n ih =>
    simp only [runWith, runNo]
    cases it.pre s with
    | some o => right; rfl
    | none =>
      simp only
      by_cases h : (rstep r s).2 = true
      · left; simp [h]
      · have h' : (rstep r s).2 = false := by simpa using h
        simp only [h', Bool.false_eq_true, ite_false]
        cases it.post s with
        | inl o => right; rfl
        | inr s' => exact ih _ s'

/-- With the rule off (`NO_STALL` or `k = 0`: `stall_on` false, 447-448) the run is the old one. -/
theorem runWith_off (it : Iter S O) (rstep : R → S → R × Bool) (hoff : ∀ r s, (rstep r s).2 = false)
    (n : ℕ) (r : R) (s : S) : runWith it rstep n r s = runNo it n s := by
  induction n generalizing r s with
  | zero => rfl
  | succ n ih =>
    simp only [runWith, runNo, hoff, Bool.false_eq_true, ite_false]
    cases it.pre s with
    | some o => rfl
    | none =>
      simp only
      cases it.post s with
      | inl o => rfl
      | inr s' => exact ih _ s'

theorem runNo_ne_stalled (it : Iter S O) (n : ℕ) (s : S) : runNo it n s ≠ .stalled := by
  induction n generalizing s with
  | zero => simp [runNo]
  | succ n ih =>
    simp only [runNo]
    cases it.pre s with
    | some o => simp
    | none =>
      simp only
      cases it.post s with
      | inl o => simp
      | inr s' => exact ih s'

/-- **The placement of the check**: an iteration that takes an optimal exit returns it, whatever
the rule says (`if stalled` comes after `return Out::Optimal`, 496-504). -/
theorem optimal_exit_kept (it : Iter S O) (rstep : R → S → R × Bool) (n : ℕ) (r : R) (s : S) (o : O)
    (h : it.pre s = some o) : runWith it rstep (n + 1) r s = .out o := by
  simp [runWith, h]

/-- The placement the first review removed: the verdict acted on before the optimal exits. -/
def runEarly (it : Iter S O) (rstep : R → S → R × Bool) : ℕ → R → S → Res O
  | 0, _, _ => .limit
  | n + 1, r, s =>
    if (rstep r s).2 then .stalled
    else
      match it.pre s with
      | some o => .out o
      | none =>
        match it.post s with
        | .inl o => .out o
        | .inr s' => runEarly it rstep n (rstep r s).1 s'

/-- **Why the check comes after the optimal exit.** An LP that is optimal at the iteration where the
gap reaches `K` keeps its answer with the code's placement and loses it with the early one. -/
theorem early_check_diverts :
    let it : Iter Unit Unit := ⟨fun _ => some (), fun _ => .inl ()⟩
    let rstep : Unit → Unit → Unit × Bool := fun _ _ => ((), true)
    runNo it 1 () = .out () ∧ runWith it rstep 1 () () = .out () ∧
      runEarly it rstep 1 () () = .stalled := by
  decide

/-- **What the placement does not cover** (finding 47): the check comes before the ratio test, so an
LP whose unbounded ray (a verified infeasibility, or the dual-infeasible exit of phase 1) appears at
the stall iteration ends `Stalled` where main finishes. -/
theorem unbounded_exit_diverted :
    let it : Iter Unit Unit := ⟨fun _ => none, fun _ => .inl ()⟩
    let rstep : Unit → Unit → Unit × Bool := fun _ _ => ((), true)
    runNo it 1 () = .out () ∧ runWith it rstep 1 () () = .stalled := by
  decide

/-! ### The stall bookkeeping (`Stall::step`, 407-416) -/

/-- `best` and `since`. -/
structure StallSt (F : Type*) where
  best : F
  since : ℕ

/-- `if obj < best - 1e-9 (1 + |best|) { best = obj; since = 0; false } else { since += 1; since >= k }`;
`improves best obj` is the code's comparison, for any float semantics (NaN never improves). -/
def stallStep {F : Type*} (improves : F → F → Bool) (k : ℕ) (st : StallSt F) (obj : F) :
    StallSt F × Bool :=
  if improves st.best obj then (⟨obj, 0⟩, false) else (⟨st.best, st.since + 1⟩, decide (k ≤ st.since + 1))

/-- `j` steps without an improvement add `j` to `since`. -/
theorem stall_since {F : Type*} (improves : F → F → Bool) (k : ℕ) (objs : List F) (st : StallSt F)
    (hno : ∀ o ∈ objs, improves st.best o = false) :
    (objs.foldl (fun st o => (stallStep improves k st o).1) st).since = st.since + objs.length ∧
      (objs.foldl (fun st o => (stallStep improves k st o).1) st).best = st.best := by
  induction objs generalizing st with
  | nil => simp
  | cons o t ih =>
    have ho : improves st.best o = false := hno o (List.mem_cons_self ..)
    have hstep : (stallStep improves k st o).1 = ⟨st.best, st.since + 1⟩ := by
      simp [stallStep, ho]
    simp only [List.foldl_cons]
    rw [hstep]
    have := ih ⟨st.best, st.since + 1⟩ (fun o' h => hno o' (List.mem_cons_of_mem _ h))
    rw [this.1, this.2, List.length_cons]
    exact ⟨by simp only; omega, rfl⟩

/-- **The gap is `K`.** After an improvement (`since = 0`), the `(j+1)`-th iteration without one
stalls exactly when `k ≤ j + 1`: the rule fires first at the `k`-th iteration without progress. -/
theorem stall_fires_at_k {F : Type*} (improves : F → F → Bool) (k : ℕ) (best : F) (objs : List F)
    (o : F) (hno : ∀ o' ∈ o :: objs, improves best o' = false) :
    (stallStep improves k (objs.foldl (fun st o => (stallStep improves k st o).1) ⟨best, 0⟩) o).2 =
      decide (k ≤ objs.length + 1) := by
  have h := stall_since improves k objs ⟨best, 0⟩ (fun o' h => hno o' (List.mem_cons_of_mem _ h))
  generalize objs.foldl (fun st o => (stallStep improves k st o).1) ⟨best, 0⟩ = st at h ⊢
  obtain ⟨h1, h2⟩ := h
  have ho : improves st.best o = false := by rw [h2]; exact hno o (List.mem_cons_self ..)
  simp [stallStep, ho, h1]

/-! ### The revised run (`run`, 781-928) -/

/-- What a revised run returns (`Rev`, 219-224). -/
inductive Rev (A : Type*)
  | done (a : A)
  | undecided
  | stalled
  deriving DecidableEq

/-- The data of one call of `run`. `mid` is the test after phase 1 (`infeas > 1e-9 c_scale`:
`Done(None)` with status Undecided, 830-832, else phase 2 from the state); `fin` the
post-processing of an exit (842-926: the certificate, the multiplier check, the primal check),
which ends `Done` or `Undecided`, never `Stalled`. -/
structure RevLP (S O A : Type*) where
  hasC : Bool
  p1 : Iter S O
  p2 : Iter S O
  p3 : Iter S O
  fuel : ℕ
  s0 : S
  mid : O → A ⊕ S
  fin : O → Rev A
  hfin : ∀ o, fin o ≠ .stalled

/-- A phase result read as `run` reads it (`IterLimit => Undecided`, `Stalled => Stalled`). -/
def bindRes (x : Res O) (k : O → Rev A) : Rev A :=
  match x with
  | .out o => k o
  | .limit => .undecided
  | .stalled => .stalled

/-- `run`, with the rule's bookkeeping `rstep` from `r0` (`Stall::new()`) in each phase with an
objective. -/
def revRun (L : RevLP S O A) (rstep : R → S → R × Bool) (r0 : R) : Rev A :=
  if L.hasC then
    bindRes (runWith L.p1 rstep L.fuel r0 L.s0) fun o1 =>
      match L.mid o1 with
      | .inl a => .done a
      | .inr s2 => bindRes (runWith L.p2 rstep L.fuel r0 s2) L.fin
  else bindRes (runNo L.p3 L.fuel L.s0) L.fin

/-- The rule off. -/
def offStep : Unit → S → Unit × Bool := fun _ _ => ((), false)

/-- `run` without the rule: main's revised run, and the retry's (`set_no_stall(true)`). -/
def revNo (L : RevLP S O A) : Rev A := revRun L offStep ()

theorem bindRes_prefix (x y : Res O) (hxy : x = .stalled ∨ x = y) (k k' : O → Rev A)
    (hk : ∀ o, k o = .stalled ∨ k o = k' o) : bindRes x k = .stalled ∨ bindRes x k = bindRes y k' := by
  rcases hxy with h | h
  · left; simp [h, bindRes]
  · subst h
    cases x with
    | out o => exact hk o
    | limit => right; rfl
    | stalled => left; rfl

/-- **(a) The prefix lemma for a whole revised run**: `Stalled`, or exactly main's result. -/
theorem rev_prefix (L : RevLP S O A) (rstep : R → S → R × Bool) (r0 : R) :
    revRun L rstep r0 = .stalled ∨ revRun L rstep r0 = revNo L := by
  unfold revNo revRun
  by_cases hc : L.hasC = true
  · simp only [hc, ite_true]
    refine bindRes_prefix _ _ ?_ _ _ ?_
    · rcases runWith_prefix L.p1 rstep L.fuel r0 L.s0 with h | h
      · exact Or.inl h
      · right; rw [h, runWith_off L.p1 offStep (fun _ _ => rfl)]
    · intro o
      cases L.mid o with
      | inl a => right; rfl
      | inr s2 =>
        refine bindRes_prefix _ _ ?_ _ _ (fun _ => Or.inr rfl)
        rcases runWith_prefix L.p2 rstep L.fuel r0 s2 with h | h
        · exact Or.inl h
        · right; rw [h, runWith_off L.p2 offStep (fun _ _ => rfl)]
  · have hc' : L.hasC = false := by simpa using hc
    right; simp [hc']

/-- So a run with the rule that finishes (`Done`: optimal, a verified infeasibility, or a
`Done(None)` refusal) returns what main's run returns. -/
theorem rev_done_eq (L : RevLP S O A) (rstep : R → S → R × Bool) (r0 : R) (a : A)
    (h : revRun L rstep r0 = .done a) : revNo L = .done a := by
  rcases rev_prefix L rstep r0 with h' | h'
  · rw [h] at h'; cases h'
  · rw [← h', h]

/-- **The retry cannot stall** (and main's run never did): with the rule off no phase ends `Stalled`,
and `fin` never returns it. -/
theorem rev_off_ne_stalled (L : RevLP S O A) : revNo L ≠ .stalled := by
  unfold revNo revRun
  have hb : ∀ (x : Res O) (k : O → Rev A), x ≠ .stalled → (∀ o, k o ≠ .stalled) →
      bindRes x k ≠ .stalled := by
    intro x k hx hk
    cases x with
    | out o => exact hk o
    | limit => simp [bindRes]
    | stalled => exact absurd rfl hx
  split
  · apply hb
    · rw [runWith_off L.p1 offStep (fun _ _ => rfl)]; exact runNo_ne_stalled _ _ _
    · intro o
      cases L.mid o with
      | inl a => simp
      | inr s2 =>
        apply hb
        · rw [runWith_off L.p2 offStep (fun _ _ => rfl)]; exact runNo_ne_stalled _ _ _
        · exact L.hfin
  · exact hb _ _ (runNo_ne_stalled _ _ _) L.hfin

/-! ### `solve_from_inner` (961-1003) -/

/-- Main (before lp-stall): the revised answer, else the tableau's. -/
def mainLP (rev : Rev A) (tab : A) : A :=
  match rev with
  | .done a => a
  | _ => tab

/-- The branch: the revised answer; after `Undecided` the tableau's; after `Stalled` the tableau's,
and when that is Undecided (`out.is_none() && last_status() == Undecided`) the answer of the retry
without the rule if it finishes (`Some(o2)`), else the tableau's with its status restored. `und` is
"Undecided" (`None` with status Undecided). -/
def branchLP (und : A → Bool) (revOn revOff : Rev A) (tab : A) : A :=
  match revOn with
  | .done a => a
  | .undecided => tab
  | .stalled => if und tab then (match revOff with
      | .done a => a
      | _ => tab) else tab

section Branch

variable (und : A → Bool) (revOn revOff : Rev A) (tab : A)
  (hpre : revOn = .stalled ∨ revOn = revOff) (hno : revOff ≠ .stalled)

include hpre hno

/-- **(b) An Undecided branch answer is main's answer.** -/
theorem branch_undec_eq (h : und (branchLP und revOn revOff tab) = true) :
    branchLP und revOn revOff tab = mainLP revOff tab := by
  rcases hpre with hs | he
  · subst hs
    simp only [branchLP] at h ⊢
    by_cases ht : und tab = true
    · simp only [ht, ite_true]
      cases revOff with
      | done a => rfl
      | undecided => rfl
      | stalled => exact absurd rfl hno
    · have ht' : und tab = false := by simpa using ht
      simp [ht'] at h
  · subst he
    cases revOn with
    | done a => rfl
    | undecided => rfl
    | stalled => exact absurd rfl hno

theorem branch_undec_main_undec (h : und (branchLP und revOn revOff tab) = true) :
    und (mainLP revOff tab) = true := by
  rw [← branch_undec_eq und revOn revOff tab hpre hno h]; exact h

/-- **(c) Every branch answer is main's or the tableau's.** -/
theorem branch_main_or_tab :
    branchLP und revOn revOff tab = mainLP revOff tab ∨ branchLP und revOn revOff tab = tab := by
  rcases hpre with hs | he
  · subst hs
    simp only [branchLP]
    by_cases ht : und tab = true
    · left
      simp only [ht, ite_true]
      cases revOff with
      | done a => rfl
      | undecided => rfl
      | stalled => exact absurd rfl hno
    · right; simp [ht]
  · subst he
    left
    cases revOn with
    | done a => rfl
    | undecided => rfl
    | stalled => exact absurd rfl hno

/-- **Where the branch differs from main**: only when the rule fired, the tableau decided, and
main's revised run had finished (`Done`) with another answer. The rare finishing LP of the change
note, and main's `Done(None)` refusals (marginal ray, 847-850; dual infeasible, 830-832). -/
theorem branch_ne_main_iff :
    branchLP und revOn revOff tab ≠ mainLP revOff tab ↔
      revOn = .stalled ∧ und tab = false ∧ ∃ a, revOff = .done a ∧ a ≠ tab := by
  constructor
  · intro hne
    rcases hpre with hs | he
    · subst hs
      by_cases ht : und tab = true
      · exfalso; apply hne
        simp only [branchLP, ht, ite_true]
        cases revOff with
        | done a => rfl
        | undecided => rfl
        | stalled => exact absurd rfl hno
      · have ht' : und tab = false := by simpa using ht
        refine ⟨rfl, ht', ?_⟩
        cases revOff with
        | done a =>
          refine ⟨a, rfl, fun hat => hne ?_⟩
          simp [branchLP, ht', mainLP, hat]
        | undecided => exact absurd (by simp [branchLP, ht', mainLP]) hne
        | stalled => exact absurd rfl hno
    · subst he
      exfalso; apply hne
      cases revOn with
      | done a => rfl
      | undecided => rfl
      | stalled => exact absurd rfl hno
  · rintro ⟨hs, ht, a, ha, hat⟩
    subst hs; subst ha
    simp [branchLP, ht, mainLP, Ne.symm hat]

/-- **(c) Soundness carries over.** If every decided answer main gives and every decided tableau
answer passes a check `Ok`, every decided branch answer passes it. -/
theorem branch_sound (Ok : A → Prop) (hmain : und (mainLP revOff tab) = false → Ok (mainLP revOff tab))
    (htab : und tab = false → Ok tab) (h : und (branchLP und revOn revOff tab) = false) :
    Ok (branchLP und revOn revOff tab) := by
  rcases branch_main_or_tab und revOn revOff tab hpre hno with he | he <;> rw [he] at h ⊢
  · exact hmain h
  · exact htab h

end Branch

/-- **(d) Bounded work**: the runs of one LP on the branch (revised, tableau, retry) and on main. -/
def branchRuns (und : A → Bool) (revOn : Rev A) (tab : A) : ℕ :=
  match revOn with
  | .done _ => 1
  | .undecided => 2
  | .stalled => if und tab then 3 else 2

def mainRuns (revOff : Rev A) : ℕ :=
  match revOff with
  | .done _ => 1
  | _ => 2

theorem branch_runs_le_three (und : A → Bool) (revOn : Rev A) (tab : A) :
    branchRuns und revOn tab ≤ 3 := by
  unfold branchRuns
  split
  · omega
  · omega
  · split <;> omega

/-- The retry is `revNo` (the rule off): it cannot return `Stalled`, so `retry_without_stall` (which
calls `rev::solve`, not `solve_from_inner`) never runs a fourth time. -/
theorem retry_not_stalled (L : RevLP S O A) : revNo L ≠ .stalled := rev_off_ne_stalled L

/-! ### The answers and the second review's case -/

/-- The answer of an LP call: a point, a verified infeasibility (`None` with status Infeasible), or
Undecided (`None` with status Undecided). -/
inductive Ans (X : Type*)
  | opt (x : X)
  | infeas
  | undec
  deriving DecidableEq

def Ans.isUndec {X : Type*} : Ans X → Bool
  | .undec => true
  | _ => false

/-- **The second review's case** (graph `masses5_N4`, 9 fewer undecided): main's revised run ends
`Done(None)` with status Undecided after a plateau (a marginal ray, or the dual-infeasible exit),
without the tableau; on the branch the rule fires first and the tableau decides. The branch answer
is the tableau's, the `tab` alternative of (c); (b) is about Undecided branch answers and does not
apply. -/
theorem plateau_marginal_case :
    let revOn : Rev (Ans Unit) := .stalled
    let revOff : Rev (Ans Unit) := .done .undec
    let tab : Ans Unit := .infeas
    branchLP Ans.isUndec revOn revOff tab = tab ∧ mainLP revOff tab = .undec ∧
      Ans.isUndec (branchLP Ans.isUndec revOn revOff tab) = false := by
  decide

/-- **(c) for Infeasible, with the existing lemma.** Both the revised path (`certificate`, lp_rev.rs
754, at 844) and the tableau (`certificate_holds`, lp_core.rs 1199) end Infeasible only on a ray that
`farkas_accept` accepts. So a branch answer Infeasible excludes every point of the box that solves
the exact system: `farkas_retry_exact` (finding 42; finding 39's box assumption, band `m ≥ 0`). -/
theorem branch_infeasible_sound {ι κ X : Type*} [Fintype ι] [Fintype κ]
    (Am : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq] (Rb : κ → ℝ)
    (hR : ∀ k, 0 ≤ Rb k) {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ)
    (Accepted : Prop)
    (hAcc : Accepted → ∃ (old : (ι → ℝ) → Prop) (marginal refineOn : Prop)
      (refine : (ι → ℝ) → Option (ι → ℝ)) (val : ι → ℝ),
      RetryAccept (fun y => old y ∧ BandAccept Am b isEq Rb m γ y) marginal refineOn refine val)
    (revOn revOff : Rev (Ans X)) (tab : Ans X)
    (hpre : revOn = .stalled ∨ revOn = revOff) (hno : revOff ≠ .stalled)
    (hrev : revOff = .done .infeas → Accepted) (htab : tab = .infeas → Accepted)
    (h : branchLP Ans.isUndec revOn revOff tab = .infeas) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ Rb k) ∧ (∀ i, ¬ isEq i → (Am *ᵥ z) i ≤ b i) ∧
      ∀ i, isEq i → (Am *ᵥ z) i = b i := by
  have hA : Accepted := by
    rcases branch_main_or_tab Ans.isUndec revOn revOff tab hpre hno with he | he <;> rw [he] at h
    · cases revOff with
      | done a =>
        simp only [mainLP] at h
        subst h; exact hrev rfl
      | undecided => exact htab h
      | stalled => exact absurd rfl hno
    · exact htab h
  obtain ⟨old, marginal, refineOn, refine, val, hacc⟩ := hAcc hA
  exact farkas_retry_exact Am b isEq Rb hR hm hγ old refine val hacc

end LpStall

end Rpopt
