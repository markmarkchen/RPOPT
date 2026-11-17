/-
tol-params (merged at d9d8382; `src/tolerances.rs`): five threshold groups, each with the principal
threshold `T = max(abs, rel × scale)` (`Tol::threshold`, 38-44), `rel = 0` by default. The radius
group reaches the certificates of findings 40 and 41 and the builder's thin rule through the factor
`radius_u() = T / 1e-8` (program.rs 358-364): the builder's threshold is `thin = 1e-8 · ru = T`
(mplcp_build.rs 221-222), the facet pair fires at `FP_FRAC · thin` (338), the two-row test cuts at
`5e-10 · tu = T / 20` and the LP rule of the members and walk branches at `1e-9 · tu = T / 10`
(mplcp.rs 2845, 2809, 1368; `tu = radius_u()`, 235).

* `tolThreshold_default`, `tolThreshold_ge_abs`, `tolThreshold_nonneg`, `tolThreshold_relative`:
  `T = abs` at `rel = 0`; a relative part only raises `T`; `T ≥ 0` for valid parts.
* `two_row_no_ball_tol`, `two_row_code_cut`, `two_row_no_ball_code`: finding 40 at any threshold. A
  fired test at `ρ ≤ max(τ, 0)` leaves no ball of radius `r ≥ 0` above `τ`; the code's
  `ρ = 5e-10 · tu`, `τ = 1e-9 · tu` satisfy it for every `tu`.
* `pair_fired_not_region_tol`, `certified_not_region_tol`, `certified_refused_step_tol`: finding 41 at
  any threshold `T ≥ 0` and any fraction at most 1; `pair_frac_gt_one`: a fraction above 1 fires on
  rows with a ball of radius `frac · T > T`; `pair_bound_padded`: any pad `≥ 0` keeps the bound.
* `thin_rule_sound`: the builder's thin rule at any `T` (LP oracle). `hasBallAbove_anti`,
  `regions_anti`, `relative_regions_sub`: raising `T` only removes regions by the builder's rule,
  and a relative part never adds one.
* `hasBallAbove_scale`, `absolute_not_scale_invariant`: a scaling of the parameters scales every
  ball, so a threshold proportional to the scale gives the same regions, and the absolute one does not.
-/
import RpoptProofs.Optimizations.FacetPair
import RpoptProofs.Optimizations.TwoRow

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

/-! ### The threshold -/

/-- `tolerances::sane` on the reals: a positive scale, else 1 (non-finite values are not modelled). -/
noncomputable def saneScale (x : ℝ) : ℝ := if 0 < x then x else 1

theorem saneScale_pos (x : ℝ) : 0 < saneScale x := by
  unfold saneScale; split_ifs with h
  · exact h
  · exact one_pos

/-- `Tol::threshold` (tolerances.rs 38-44). -/
noncomputable def tolThreshold (abs rel scale : ℝ) : ℝ :=
  if rel = 0 then abs else max abs (rel * saneScale scale)

/-- At `rel = 0` (the default) the threshold is `abs` exactly, whatever the scale. -/
theorem tolThreshold_default (a s : ℝ) : tolThreshold a 0 s = a := by simp [tolThreshold]

/-- A relative part only raises the threshold. -/
theorem tolThreshold_ge_abs (a rel s : ℝ) : a ≤ tolThreshold a rel s := by
  unfold tolThreshold; split_ifs
  · exact le_rfl
  · exact le_max_left _ _

/-- Valid parts (`Tolerances::validate`: finite and `≥ 0`) give `T ≥ 0`. -/
theorem tolThreshold_nonneg {a : ℝ} (ha : 0 ≤ a) (rel s : ℝ) : 0 ≤ tolThreshold a rel s :=
  ha.trans (tolThreshold_ge_abs a rel s)

/-- `Tolerances::relative` (`abs = 0`): the threshold is `rel × scale`. -/
theorem tolThreshold_relative {rel s : ℝ} (hr : 0 < rel) (hs : 0 < s) :
    tolThreshold 0 rel s = rel * s := by
  have hne : rel ≠ 0 := hr.ne'
  simp only [tolThreshold, hne, ↓reduceIte, saneScale, hs]
  exact max_eq_right (by positivity)

/-! ### Finding 40 at any threshold -/

variable {δ : Type*} [Fintype δ]

/-- **The two-row test at any threshold.** If it fires at `ρ` and `ρ ≤ max(τ, 0)`, the member's piece
has no Euclidean ball of radius `r ≥ 0` above `τ` (the LP rule emits a member for a radius above `τ`;
the LP's radius is `≥ 0`). -/
theorem two_row_no_ball_tol {π : Type*} [Fintype π] [DecidableEq δ] (N : Matrix π δ ℝ)
    (g : π → ℝ) (hN : Nᵀ * N = 1) (hNg : Nᵀ *ᵥ g = 0) (b0 : ℝ) (lo hi : π → ℝ) {m : ℕ}
    (e : Fin m → δ → ℝ) (f : Fin m → ℝ) (hunit : ∀ i, e i ⬝ᵥ e i = 1) (base : ℕ) {ρ τ : ℝ}
    (hρ : ρ ≤ max τ 0)
    (hfire : TwoRowFires e f base (Real.sqrt (∑ k, max (lo k ^ 2) (hi k ^ 2))) ρ)
    (P : Set (δ → ℝ)) (hProws : ∀ x ∈ P, ∀ i, e i ⬝ᵥ x ≤ f i)
    (hPbox : ∀ x ∈ P, ∀ k, lo k ≤ (N *ᵥ x + b0 • g) k ∧ (N *ᵥ x + b0 • g) k ≤ hi k) :
    ¬ ∃ c : δ → ℝ, ∃ r : ℝ, 0 ≤ r ∧ τ < r ∧
      ∀ x : δ → ℝ, (x - c) ⬝ᵥ (x - c) ≤ r ^ 2 → x ∈ P := by
  rintro ⟨c, r, hr0, hr, hball⟩
  have hcP : c ∈ P := hball c (by rw [sub_self, zero_dotProduct]; positivity)
  have hrows : ∀ i, e i ⬝ᵥ c + r ≤ f i := fun i =>
    row_of_ball (hunit i) fun x hx => hProws x (hball x hx) i
  have hc := facet_coord_abs_le N g hN hNg b0 lo hi c (hPbox c hcP)
  have hlt := two_row_empty_sound hfire hrows hc
  rcases le_max_iff.mp hρ with h | h <;> linarith

/-- The code's cut `5e-10 · tu` against its LP threshold `1e-9 · tu`, for every factor `tu`. -/
theorem two_row_code_cut (tu : ℝ) : 5 / 10 ^ 10 * tu ≤ max (1 / 10 ^ 9 * tu) 0 := by
  rcases le_total 0 tu with h | h
  · exact le_max_of_le_left (by nlinarith)
  · exact le_max_of_le_right (by nlinarith)

/-- **Finding 40 with the radius group** (`two_row_empty(.., p.tu)`, mplcp.rs 2778, 2843-2865; the LP
rule `s.x[d1] > 1e-9 · p.tu`, 2809): for every `tu` the test discards only members that the LP rule
discards. -/
theorem two_row_no_ball_code {π : Type*} [Fintype π] [DecidableEq δ] (N : Matrix π δ ℝ)
    (g : π → ℝ) (hN : Nᵀ * N = 1) (hNg : Nᵀ *ᵥ g = 0) (b0 : ℝ) (lo hi : π → ℝ) {m : ℕ}
    (e : Fin m → δ → ℝ) (f : Fin m → ℝ) (hunit : ∀ i, e i ⬝ᵥ e i = 1) (base : ℕ) (tu : ℝ)
    (hfire : TwoRowFires e f base (Real.sqrt (∑ k, max (lo k ^ 2) (hi k ^ 2))) (5 / 10 ^ 10 * tu))
    (P : Set (δ → ℝ)) (hProws : ∀ x ∈ P, ∀ i, e i ⬝ᵥ x ≤ f i)
    (hPbox : ∀ x ∈ P, ∀ k, lo k ≤ (N *ᵥ x + b0 • g) k ∧ (N *ᵥ x + b0 • g) k ≤ hi k) :
    ¬ ∃ c : δ → ℝ, ∃ r : ℝ, 0 ≤ r ∧ 1 / 10 ^ 9 * tu < r ∧
      ∀ x : δ → ℝ, (x - c) ⬝ᵥ (x - c) ≤ r ^ 2 → x ∈ P :=
  two_row_no_ball_tol N g hN hNg b0 lo hi e f hunit base (two_row_code_cut tu) hfire P hProws hPbox

/-! ### Finding 41 at any threshold -/

variable {π : Type*} [Fintype π]

/-- **The facet-pair certificate at any threshold.** With `T ≥ 0`, a fraction at most 1 and every
point of the rows in `[l, h]`, a fired pair leaves the rows no ball above `T`. -/
theorem pair_fired_not_region_tol {ι : Type*} (e : ι → π → ℝ) (f : ι → ℝ) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, e i ⬝ᵥ c ≤ f i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι) {T frac : ℝ}
    (hT : 0 ≤ T) (hfrac : frac ≤ 1) (hfire : pairBound (e i) (e j) (f i) (f j) l h ≤ frac * T) :
    ¬ HasBallAbove e f T := by
  rintro ⟨c, r, hr, hrows⟩
  have hc : ∀ k, l k ≤ c k ∧ c k ≤ h k := hP c fun i => by
    have := hrows i
    have : 0 ≤ r := hT.trans hr.le
    linarith
  have hb := pair_bound_sound (hrows i) (hrows j) hc
  nlinarith [mul_le_mul_of_nonneg_right hfrac hT]

/-- The certified `Empty` at any threshold `T ≥ 0` and fraction at most 1 refuses a non-region by the
builder's rule at `T`. -/
theorem certified_not_region_tol {α ι : Type*} (rows : α → (ι → π → ℝ) × (ι → ℝ)) (Rg : Set α)
    {T frac : ℝ} (hT : 0 ≤ T) (hfrac : frac ≤ 1)
    (hRg : ∀ y ∈ Rg, HasBallAbove (rows y).1 (rows y).2 T) (y : α) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, (rows y).1 i ⬝ᵥ c ≤ (rows y).2 i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι)
    (hfire : pairBound ((rows y).1 i) ((rows y).1 j) ((rows y).2 i) ((rows y).2 j) l h ≤
      frac * T) : y ∉ Rg := fun hy =>
  pair_fired_not_region_tol _ _ l h hP i j hT hfrac hfire (hRg y hy)

/-- The same `Empty` is a `refused` step of `LoopStep` (finding 29). -/
theorem certified_refused_step_tol {α ι : Type*} [DecidableEq α] {adj : α → α → Prop} {Rg : Set α}
    {L : ℕ} (rows : α → (ι → π → ℝ) × (ι → ℝ)) {T frac : ℝ} (hT : 0 ≤ T) (hfrac : frac ≤ 1)
    (hRg : ∀ y ∈ Rg, HasBallAbove (rows y).1 (rows y).2 T) (σ : LoopState α) (y x : α)
    (hb : σ.busy y = some x) (l h : π → ℝ)
    (hP : ∀ c, (∀ i, (rows y).1 i ⬝ᵥ c ≤ (rows y).2 i) → ∀ k, l k ≤ c k ∧ c k ≤ h k) (i j : ι)
    (hfire : pairBound ((rows y).1 i) ((rows y).1 j) ((rows y).2 i) ((rows y).2 j) l h ≤
      frac * T) :
    LoopStep adj Rg L σ
      { σ with
        tries := Function.update σ.tries y 0
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } :=
  LoopStep.refused σ y x hb (certified_not_region_tol rows Rg hT hfrac hRg y l h hP i j hfire)

/-- **The fraction must stay at most 1.** With `T > 0` and `frac > 1` the rows `θ ≤ frac T`,
`-θ ≤ frac T` fire the certificate on `[-1, 1]` (bound `frac T`) and have a ball of radius
`frac T > T`. -/
theorem pair_frac_gt_one {T frac : ℝ} (hT : 0 < T) (hfrac : 1 < frac) :
    pairBound (slabRows 0) (slabRows 1) (frac * T) (frac * T) ![-1] ![1] ≤ frac * T ∧
      HasBallAbove slabRows ![frac * T, frac * T] T := by
  refine ⟨?_, ⟨![0], frac * T, by nlinarith, fun i => ?_⟩⟩
  · norm_num [pairBound, slabRows]
  · fin_cases i <;> simp [slabRows, dotProduct]

/-- **Any pad `≥ 0` keeps the bound** (the pad `1e-9 (ru + |v|)` of `pair_bound`, mplcp_build.rs 160,
is `≥ 0` when `ru ≥ 0`): a centre in `[l, h]` lies in the padded box. -/
theorem pair_bound_padded {ei ej c l h p : π → ℝ} {fi fj r : ℝ} (hp : ∀ k, 0 ≤ p k)
    (hi : ei ⬝ᵥ c + r ≤ fi) (hj : ej ⬝ᵥ c + r ≤ fj) (hc : ∀ k, l k ≤ c k ∧ c k ≤ h k) :
    r ≤ pairBound ei ej fi fj (l - p) (h + p) :=
  pair_bound_sound hi hj fun k => by
    simp only [Pi.sub_apply, Pi.add_apply]
    exact ⟨by linarith [hc k, hp k], by linarith [hc k, hp k]⟩

/-! ### The builder's thin rule -/

/-- **The thin rule at any threshold** (LP oracle): a radius `r*` that bounds every ball, at most `T`,
leaves no ball above `T`. -/
theorem thin_rule_sound {ι : Type*} (e : ι → π → ℝ) (f : ι → ℝ) {rstar T : ℝ}
    (hmax : ∀ c r, (∀ i, e i ⬝ᵥ c + r ≤ f i) → r ≤ rstar) (h : rstar ≤ T) :
    ¬ HasBallAbove e f T := by
  rintro ⟨c, r, hr, hrows⟩
  linarith [hmax c r hrows]

/-- A ball above `T'` is a ball above every `T ≤ T'`. -/
theorem hasBallAbove_anti {ι : Type*} {e : ι → π → ℝ} {f : ι → ℝ} {T T' : ℝ} (h : T ≤ T')
    (hb : HasBallAbove e f T') : HasBallAbove e f T := by
  obtain ⟨c, r, hr, hrows⟩ := hb
  exact ⟨c, r, lt_of_le_of_lt h hr, hrows⟩

/-- **Raising the threshold only removes regions** by the builder's rule. -/
theorem regions_anti {α ι : Type*} (rows : α → (ι → π → ℝ) × (ι → ℝ)) {T T' : ℝ} (h : T ≤ T') :
    {y | HasBallAbove (rows y).1 (rows y).2 T'} ⊆ {y | HasBallAbove (rows y).1 (rows y).2 T} :=
  fun _ hy => hasBallAbove_anti h hy

/-- **A relative part never adds a region**: the regions at `max(abs, rel × scale)` are among those at
`abs`; the difference is the sets whose largest ball has radius in `(abs, T]`. -/
theorem relative_regions_sub {α ι : Type*} (rows : α → (ι → π → ℝ) × (ι → ℝ)) (a rel s : ℝ) :
    {y | HasBallAbove (rows y).1 (rows y).2 (tolThreshold a rel s)} ⊆
      {y | HasBallAbove (rows y).1 (rows y).2 a} :=
  regions_anti rows (tolThreshold_ge_abs a rel s)

/-! ### Scaling -/

/-- **A scaling of the parameters scales every ball.** Under `θ ↦ s θ` (`s > 0`) unit rows keep their
normals and their offsets become `s f`; a ball above `s T` of the scaled rows is a ball above `T` of
the original ones, and conversely. -/
theorem hasBallAbove_scale {ι : Type*} (e : ι → π → ℝ) (f : ι → ℝ) {s T : ℝ} (hs : 0 < s) :
    HasBallAbove e (fun i => s * f i) (s * T) ↔ HasBallAbove e f T := by
  constructor
  · rintro ⟨c, r, hr, hrows⟩
    refine ⟨s⁻¹ • c, r / s, ?_, fun i => ?_⟩
    · rw [lt_div_iff₀ hs]; linarith
    · have := hrows i
      rw [dotProduct_smul, smul_eq_mul]
      have hs' : s⁻¹ * (e i ⬝ᵥ c) + r / s = s⁻¹ * (e i ⬝ᵥ c + r) := by
        rw [div_eq_inv_mul]; ring
      rw [hs']
      calc s⁻¹ * (e i ⬝ᵥ c + r) ≤ s⁻¹ * (s * f i) :=
            mul_le_mul_of_nonneg_left this (inv_nonneg.mpr hs.le)
        _ = f i := by field_simp
  · rintro ⟨c, r, hr, hrows⟩
    refine ⟨s • c, s * r, by nlinarith, fun i => ?_⟩
    have := hrows i
    rw [dotProduct_smul, smul_eq_mul]
    nlinarith

/-- **The absolute threshold is not scale-invariant.** The slab `-2e-8 ≤ θ ≤ 2e-8` has a ball above
`1e-8`; scaled by `1/10` it has none, at the same absolute threshold. -/
theorem absolute_not_scale_invariant :
    HasBallAbove slabRows ![2 / 10 ^ 8, 2 / 10 ^ 8] (1 / 10 ^ 8) ∧
      ¬ HasBallAbove slabRows (fun i => 1 / 10 * ![2 / 10 ^ 8, 2 / 10 ^ 8] i) (1 / 10 ^ 8) := by
  refine ⟨⟨![0], 2 / 10 ^ 8, by norm_num, fun i => ?_⟩, ?_⟩
  · fin_cases i <;> norm_num [slabRows, dotProduct]
  · rintro ⟨c, r, hr, hrows⟩
    have h0 := hrows 0
    have h1 := hrows 1
    simp [slabRows, dotProduct] at h0 h1
    linarith

end Rpopt
