/-
The facet-pair certificate (merged at 5ab53dc, on by default at fraction 0.1; 0.85 since fp-frac,
b8e532f): mplcp_build.rs
`pair_bound` (147-201) and its use in `build_region` (314-345); the law retry of mplcp.rs
`build_cand` (6078-6151, `RETRY_MASK` 0x4f at 4863, `LAW_RETRY_ON` 5134).

The builder's rows are unit rows `e_i·θ ≤ f_i` (normalised at 255-261), and its Chebyshev LPs
maximise `r` subject to `e_i·c + r ≤ f_i`.

* `box_support`, `pair_bound_sound`: for any two rows and any centre in a box `[l, h]`,
  `r ≤ (f_i + f_j + Σ_k max(-s_k l_k, -s_k h_k)) / 2`, `s = e_i + e_j`.
* `pair_bound_widened`: a centre that leaves the box by `δ_k` adds `Σ_k |s_k| δ_k / 2`; the code's pad
  `1e-9 (1 + |v|)` is such a `δ`. `facet_pair_sum_sq`, `near_opposite_sum_sq`: the selected pairs
  have `|s|₂² ≤ 8e-6` (facet selection) and `≤ 2e-6` (all near-opposite pairs, mode 3).
* `pair_fired_bound`: the minimum over the selected pairs is a bound too (the selection only
  chooses pairs).
* `mem_box_of_theta_rows`, `mem_box_of_law`, `law_active_of_eq`: where the box comes from. From
  `A_t` the rows are rows of the set. From the `(x, θ)` projection a parameter is in the box when its
  law satisfies the inactive rows (rows of the set) and the active rows: the assumption of the
  review, exact for the active-set law (`law_active_of_eq`), up to the law's noise for a tableau law.
* `pair_fired_not_region`: a fired certificate leaves the rows no ball of radius above
  `THIN_RADIUS`, so the set is no region by the builder's rule; `certified_not_region`,
  `certified_refused_step`: the active-set-law `Empty` is a `refused` step of `LoopStep`.
* `lawRetry` models the retry: `certified_tableau_outcome`, `certified_tableau_final`: under the
  defaults a certified tableau-law call (class 3) ends as the active-set-law build ends (or undecided
  on a memo hit), so every final refusal comes from the active-set law; `retry_final_sound` gives the
  `refused` hypothesis. `certified_tableau_no_retry`, `tableau_cert_not_proof`: without bit 3 the call
  would be final, and a fired certificate on a tableau law's rows proves nothing about the active-set
  law's rows.
-/
import RpoptProofs.Optimizations.Release

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {π : Type*} [Fintype π]

/-- **The support of a box**: on `l ≤ c ≤ h`, `-(s·c) ≤ Σ_k max(-s_k l_k, -s_k h_k)`, wherever the
box lies relative to the origin. -/
theorem box_support (s l h c : π → ℝ) (hc : ∀ k, l k ≤ c k ∧ c k ≤ h k) :
    -(s ⬝ᵥ c) ≤ ∑ k, max (-(s k) * l k) (-(s k) * h k) := by
  simp only [dotProduct]
  rw [← Finset.sum_neg_distrib]
  refine Finset.sum_le_sum fun k _ => ?_
  obtain ⟨h1, h2⟩ := hc k
  rcases le_total 0 (s k) with hs | hs
  · exact le_max_of_le_left (by nlinarith)
  · exact le_max_of_le_right (by nlinarith)

/-- The bound of `pair_bound` for rows `i`, `j` and the box `[l, h]` (the code's padded box). -/
noncomputable def pairBound (ei ej : π → ℝ) (fi fj : ℝ) (l h : π → ℝ) : ℝ :=
  (fi + fj + ∑ k, max (-(ei k + ej k) * l k) (-(ei k + ej k) * h k)) / 2

/-- **The facet-pair bound.** A ball `(c, r)` of two unit rows with its centre in `[l, h]` has
`r ≤ pairBound`. -/
theorem pair_bound_sound {ei ej c l h : π → ℝ} {fi fj r : ℝ} (hi : ei ⬝ᵥ c + r ≤ fi)
    (hj : ej ⬝ᵥ c + r ≤ fj) (hc : ∀ k, l k ≤ c k ∧ c k ≤ h k) : r ≤ pairBound ei ej fi fj l h := by
  have hs := box_support (ei + ej) l h c hc
  rw [add_dotProduct] at hs
  simp only [Pi.add_apply] at hs
  unfold pairBound
  linarith

/-- **A centre outside the box.** If the centre leaves `[l, h]` by at most `δ_k ≥ 0`, the bound
grows by `Σ_k |s_k| δ_k / 2`. -/
theorem pair_bound_widened {ei ej c l h δ : π → ℝ} {fi fj r : ℝ} (hδ : ∀ k, 0 ≤ δ k)
    (hi : ei ⬝ᵥ c + r ≤ fi) (hj : ej ⬝ᵥ c + r ≤ fj)
    (hc : ∀ k, l k - δ k ≤ c k ∧ c k ≤ h k + δ k) :
    r ≤ pairBound ei ej fi fj l h + (∑ k, |ei k + ej k| * δ k) / 2 := by
  have h1 := pair_bound_sound hi hj (l := l - δ) (h := h + δ) (fun k => by
    simpa only [Pi.sub_apply, Pi.add_apply] using hc k)
  have h2 : ∑ k, max (-(ei k + ej k) * (l - δ) k) (-(ei k + ej k) * (h + δ) k) ≤
      ∑ k, max (-(ei k + ej k) * l k) (-(ei k + ej k) * h k) + ∑ k, |ei k + ej k| * δ k := by
    rw [← Finset.sum_add_distrib]
    refine Finset.sum_le_sum fun k _ => ?_
    simp only [Pi.sub_apply, Pi.add_apply]
    have ha : (ei k + ej k) * δ k ≤ |ei k + ej k| * δ k :=
      mul_le_mul_of_nonneg_right (le_abs_self _) (hδ k)
    have hb : -((ei k + ej k) * δ k) ≤ |ei k + ej k| * δ k :=
      le_trans (by rw [← neg_mul]) (mul_le_mul_of_nonneg_right (neg_le_abs _) (hδ k))
    refine max_le ?_ ?_
    · have := le_max_left (-(ei k + ej k) * l k) (-(ei k + ej k) * h k)
      nlinarith
    · have := le_max_right (-(ei k + ej k) * l k) (-(ei k + ej k) * h k)
      nlinarith
  unfold pairBound at h1 ⊢
  linarith

/-- The pairs the code tries are near-opposite: `e_i·e_j ≤ -(1 - η)` for unit rows gives
`|e_i + e_j|₂² ≤ 2η` (`η = 1e-6`), so a box violation enters the bound only weakly. -/
theorem near_opposite_sum_sq {ei ej : π → ℝ} (hi : ei ⬝ᵥ ei = 1) (hj : ej ⬝ᵥ ej = 1) {η : ℝ}
    (hd : ei ⬝ᵥ ej ≤ -(1 - η)) : (ei + ej) ⬝ᵥ (ei + ej) ≤ 2 * η := by
  rw [add_dotProduct, dotProduct_add, dotProduct_add, hi, hj, dotProduct_comm ej ei]
  linarith

/-- The pairs of the facet selection (mode 1): a row near the parent normal `a` and a row near `-a`,
`e_i·a ≥ 1 - η` and `e_j·a ≤ -(1 - η)` for unit vectors, give `|e_i + e_j|₂² ≤ 8η`; with
`η = 1e-6`, `|s|₂ ≤ 2.83e-3` (the review's `|s| ≤ 2.8e-3`). -/
theorem facet_pair_sum_sq {ei ej a : π → ℝ} (hi : ei ⬝ᵥ ei = 1) (hj : ej ⬝ᵥ ej = 1)
    (ha : a ⬝ᵥ a = 1) {η : ℝ} (hpi : 1 - η ≤ ei ⬝ᵥ a) (hnj : ej ⬝ᵥ a ≤ -(1 - η)) :
    (ei + ej) ⬝ᵥ (ei + ej) ≤ 8 * η := by
  have h0 : 0 ≤ (ei - ej - (2 : ℝ) • a) ⬝ᵥ (ei - ej - (2 : ℝ) • a) := by
    simp only [dotProduct]; exact Finset.sum_nonneg fun k _ => mul_self_nonneg _
  simp only [sub_dotProduct, dotProduct_sub, smul_dotProduct, dotProduct_smul, smul_eq_mul] at h0
  rw [add_dotProduct, dotProduct_add, dotProduct_add]
  rw [dotProduct_comm a ei, dotProduct_comm a ej, dotProduct_comm ej ei] at h0
  rw [dotProduct_comm ej ei]
  nlinarith

/-- **The minimum over the selected pairs.** If every selected pair bounds `r`, a selected pair
with bound at most `τ` gives `r ≤ τ`. -/
theorem pair_fired_bound {κ : Type*} (S : Set κ) (pb : κ → ℝ) {r τ : ℝ}
    (hsound : ∀ p ∈ S, r ≤ pb p) (hfire : ∃ p ∈ S, pb p ≤ τ) : r ≤ τ := by
  obtain ⟨p, hp, h⟩ := hfire
  exact (hsound p hp).trans h

/-! ### Where the box comes from -/

/-- **The box from `A_t`.** If the set's rows include `A_t θ ≤ b_t` and `[lo, hi]` contains
`{A_t θ ≤ b_t}`, every point of the set lies in the box. -/
theorem mem_box_of_theta_rows {τι : Type*} [Fintype τι] (At : Matrix τι π ℝ) (bt : τι → ℝ)
    (lo hi : π → ℝ) (hbox : ∀ θ, (∀ i, (At *ᵥ θ) i ≤ bt i) → ∀ k, lo k ≤ θ k ∧ θ k ≤ hi k)
    {θ : π → ℝ} (hrows : ∀ i, (At *ᵥ θ) i ≤ bt i) : ∀ k, lo k ≤ θ k ∧ θ k ≤ hi k :=
  hbox θ hrows

/-- **The box from the `(x, θ)` projection** (`theta_bbox` without `A_t`). The program's rows in
`(x, θ)` are `G x ≤ w + S θ`, and `[lo, hi]` contains the `θ` of every feasible pair. A parameter
whose law `x(θ)` satisfies the inactive rows (rows of the region) and the active rows lies in the
box. The second hypothesis is the assumption of the review: it holds for the active-set law
(`law_active_of_eq`) and up to the law's noise for a tableau law. -/
theorem mem_box_of_law {ρι ξ : Type*} [Fintype ξ] (G : Matrix ρι ξ ℝ) (S : Matrix ρι π ℝ)
    (w : ρι → ℝ) (lo hi : π → ℝ)
    (hproj : ∀ x θ, (∀ i, (G *ᵥ x) i ≤ w i + (S *ᵥ θ) i) → ∀ k, lo k ≤ θ k ∧ θ k ≤ hi k)
    (act : Set ρι) (X : (π → ℝ) → ξ → ℝ) {θ : π → ℝ}
    (hinact : ∀ i ∉ act, (G *ᵥ X θ) i ≤ w i + (S *ᵥ θ) i)
    (hact : ∀ i ∈ act, (G *ᵥ X θ) i ≤ w i + (S *ᵥ θ) i) : ∀ k, lo k ≤ θ k ∧ θ k ≤ hi k := by
  refine hproj (X θ) θ fun i => ?_
  by_cases h : i ∈ act
  · exact hact i h
  · exact hinact i h

/-- The active-set law solves the active rows at equality, so it satisfies them. -/
theorem law_active_of_eq {ρι ξ : Type*} [Fintype ξ] (G : Matrix ρι ξ ℝ) (S : Matrix ρι π ℝ)
    (w : ρι → ℝ) (act : Set ρι) (X : (π → ℝ) → ξ → ℝ) {θ : π → ℝ}
    (heq : ∀ i ∈ act, (G *ᵥ X θ) i = w i + (S *ᵥ θ) i) :
    ∀ i ∈ act, (G *ᵥ X θ) i ≤ w i + (S *ᵥ θ) i := fun i hi => (heq i hi).le

/-! ### The builder's rule and the final refusal -/

/-- `THIN_RADIUS` (mplcp_build.rs 104) and the default `FP_FRAC` (122): 0.1 at 5ab53dc, 0.85 since
fp-frac (b8e532f). The proofs need only `FP_FRAC ≤ 1` (`pair_fired_not_region_tol`). -/
noncomputable def thinRadius : ℝ := 1 / 10 ^ 8
noncomputable def fpFrac : ℝ := 85 / 100

/-- The rows `e·θ ≤ f` have a Chebyshev ball of radius above `τ`. The builder builds a set only when
its rows have one with `τ = THIN_RADIUS` (the warm LP's radius must exceed it, the cold LP's too). -/
def HasBallAbove {ι : Type*} (e : ι → π → ℝ) (f : ι → ℝ) (τ : ℝ) : Prop :=
  ∃ c : π → ℝ, ∃ r : ℝ, τ < r ∧ ∀ i, e i ⬝ᵥ c + r ≤ f i

/-- **A fired certificate leaves no ball above `THIN_RADIUS`.** If every point of the rows lies in
the box `[l, h]` and some pair has `pairBound ≤ frac · THIN_RADIUS` with `frac ≤ 1`, the rows have
no Chebyshev ball of radius above `THIN_RADIUS`. -/
theorem pair_fired_not_region {ι : Type*} (e : ι → π → ℝ) (f : ι → ℝ) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, e i ⬝ᵥ c ≤ f i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι) {frac : ℝ}
    (hfrac : frac ≤ 1) (hfire : pairBound (e i) (e j) (f i) (f j) l h ≤ frac * thinRadius) :
    ¬ HasBallAbove e f thinRadius := by
  rintro ⟨c, r, hr, hrows⟩
  have ht : (0 : ℝ) < thinRadius := by norm_num [thinRadius]
  have hc : ∀ k, l k ≤ c k ∧ c k ≤ h k := hP c fun i => by linarith [hrows i]
  have hb := pair_bound_sound (hrows i) (hrows j) hc
  nlinarith

/-- **The certified `Empty` refuses a non-region.** With `R` the sets that are regions by the
builder's rule (each has a ball above `THIN_RADIUS` in its rows under the active-set law), a set
whose active-set-law rows fire the certificate at the default fraction is not in `R`. -/
theorem certified_not_region {α ι : Type*} (rows : α → (ι → π → ℝ) × (ι → ℝ)) (R : Set α)
    (hR : ∀ y ∈ R, HasBallAbove (rows y).1 (rows y).2 thinRadius) (y : α) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, (rows y).1 i ⬝ᵥ c ≤ (rows y).2 i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι)
    (hfire : pairBound ((rows y).1 i) ((rows y).1 j) ((rows y).2 i) ((rows y).2 j) l h ≤
      fpFrac * thinRadius) : y ∉ R := fun hy =>
  pair_fired_not_region _ _ l h hP i j (by norm_num [fpFrac]) hfire (hR y hy)

/-- **The certified `Empty` is a `refused` step of the loop** (finding 29), so `release_complete`
and `built_eq_reach_iff` hold on every run that takes it. -/
theorem certified_refused_step {α ι : Type*} [DecidableEq α] {adj : α → α → Prop} {R : Set α}
    {L : ℕ} (rows : α → (ι → π → ℝ) × (ι → ℝ))
    (hR : ∀ y ∈ R, HasBallAbove (rows y).1 (rows y).2 thinRadius) (σ : LoopState α) (y x : α)
    (hb : σ.busy y = some x) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, (rows y).1 i ⬝ᵥ c ≤ (rows y).2 i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι)
    (hfire : pairBound ((rows y).1 i) ((rows y).1 j) ((rows y).2 i) ((rows y).2 j) l h ≤
      fpFrac * thinRadius) :
    LoopStep adj R L σ
      { σ with
        tries := Function.update σ.tries y 0
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } :=
  LoopStep.refused σ y x hb (certified_not_region rows R hR y l h hP i j hfire)

/-! ### The tableau-law path: the law retry -/

/-- The outcome of one `build_checked` call, with the retry class of a `Thin` refusal. -/
inductive BuildOutcome
  | built
  | empty
  | thin (cls : ℕ)
  | undecided
  | singular
  deriving DecidableEq

/-- A final refusal (finding 29): `Empty`, `Thin` and `Singular` (the release of task #113 aside). -/
def BuildOutcome.IsFinal : BuildOutcome → Prop
  | .empty => True
  | .thin _ => True
  | .singular => True
  | _ => False

/-- `build_cand` under a tableau law (mplcp.rs 6078-6151): a `Thin` refusal of class `c` is built
again with the active-set law (`second`) when the law retry is on and bit `c` of `RETRY_MASK` is set;
a memo hit ends undecided. Other first outcomes stand. -/
def lawRetry (mask : ℕ) (retryOn memoHit : Bool) (first second : BuildOutcome) : BuildOutcome :=
  match first with
  | .thin c => if retryOn && mask.testBit c then (if memoHit then .undecided else second) else .thin c
  | o => o

/-- The default mask `0x4f` retries class 3 (the certified tableau-law call) and not class 5. -/
theorem retry_mask_default : (0x4f : ℕ).testBit 3 = true ∧ (0x4f : ℕ).testBit 5 = false := by
  decide

/-- **A certified tableau-law call is built again.** With the retry on and bit 3 set, the outcome
of `Thin` class 3 is the active-set-law build's, or undecided on a memo hit. -/
theorem certified_tableau_outcome {mask : ℕ} (hbit : mask.testBit 3 = true) (memo : Bool)
    (second : BuildOutcome) :
    lawRetry mask true memo (.thin 3) second = if memo then .undecided else second := by
  simp [lawRetry, hbit]

/-- **Every final refusal of a certified tableau-law call is the active-set law's.** -/
theorem certified_tableau_final {mask : ℕ} (hbit : mask.testBit 3 = true) {memo : Bool}
    {second : BuildOutcome} (hfin : (lawRetry mask true memo (.thin 3) second).IsFinal) :
    lawRetry mask true memo (.thin 3) second = second := by
  rw [certified_tableau_outcome hbit] at hfin ⊢
  cases memo
  · rfl
  · exact hfin.elim

/-- **The `refused` hypothesis on the tableau path.** If the active-set-law build refuses only
non-regions (a fired certificate there: `certified_not_region`; the LP rule: finding 29), every
final refusal of the composed build refuses a non-region. -/
theorem retry_final_sound {α : Type*} {R : Set α} {y : α} {mask : ℕ} (hbit : mask.testBit 3 = true)
    {memo : Bool} {second : BuildOutcome} (hsecond : second.IsFinal → y ∉ R)
    (hfin : (lawRetry mask true memo (.thin 3) second).IsFinal) : y ∉ R := by
  have h := certified_tableau_final hbit hfin
  rw [h] at hfin
  exact hsecond hfin

/-- **Without bit 3 the certified call is final**, whatever the active-set law would give. -/
theorem certified_tableau_no_retry {mask : ℕ} (hbit : mask.testBit 3 = false) (retryOn memo : Bool)
    (second : BuildOutcome) : lawRetry mask retryOn memo (.thin 3) second = .thin 3 := by
  simp [lawRetry, hbit]

/-- Two rows `θ ≤ f₁`, `-θ ≤ f₂` in one parameter. -/
noncomputable def slabRows : Fin 2 → Fin 1 → ℝ := ![![1], ![-1]]

/-- **A fired certificate on a tableau law's rows proves nothing about the active-set law's.** The
tableau law's offsets `(0, 0)` fire the certificate (bound 0 on the box `[-1, 1]`), while the
active-set law's offsets, `1e-7` away, have a ball of radius `1e-7 > THIN_RADIUS`. -/
theorem tableau_cert_not_proof :
    pairBound (slabRows 0) (slabRows 1) 0 0 ![-1] ![1] ≤ fpFrac * thinRadius ∧
      HasBallAbove slabRows ![1 / 10 ^ 7, 1 / 10 ^ 7] thinRadius := by
  refine ⟨?_, ⟨![0], 1 / 10 ^ 7, by norm_num [thinRadius], fun i => ?_⟩⟩
  · norm_num [pairBound, slabRows, fpFrac, thinRadius]
  · fin_cases i <;> norm_num [slabRows, dotProduct]

end Rpopt
