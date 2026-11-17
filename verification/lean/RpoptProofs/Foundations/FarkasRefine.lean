/-
lemke-regress (merged at 3c36839; lines at d9d8382): `solver/lp_core.rs` `farkas_accept` (297-314),
`farkas_retry` (319-329), `refine_ray` (251-292), `farkas_raw` (333-513) with the band `MARGIN`
(138-156, read at 374), and the box of audit-lp (393-475: the declared box, the box of the LP's own
one-nonzero rows, else the assumed `max(FARKAS_R_DEFAULT, 100 · offset)`).

The ray refinement. A ray that the old checks accept and the bound refuses is projected (two
minimum-norm steps on the support rows, inequality multipliers clamped at 0) and the result goes
through the same `farkas_raw`: clamped again, and every term of the bound recomputed from it.

* `farkas_accept_band`, `farkas_band_exact`: finding 39's lemma with the band `m` in place of
  `1e-9`; for `m ≥ 0` the exact system has no point in the box.
* `band_accept_anti`: a ray accepted at a band `m'` is accepted at every `m ≤ m'` (the band `1e-12`
  of the Chebyshev LP accepts every ray the band `1e-9` accepts).
* `farkas_band_neg`: for `m < 0` the bound accepts a ray of a feasible system (why
  `set_cheb_margin` clamps the band at 0).
* `retry_sound`, `farkas_retry_sound`, `farkas_retry_exact`: `farkas_accept` with any refinement
  procedure accepts only what one `farkas_raw` call accepts, so its acceptances are sound under the
  box assumption of finding 39, however the refined ray was obtained.
* `farkas_null_ray`: an exact null ray (`yᵀA = 0`, what the refinement aims at) proves emptiness of
  the band system with no box at all.
* `mulVec_one_nonzero`, `own_row_upper`, `own_row_lower`, `own_box_abs`, `own_row_box`,
  `farkas_band_own`: audit-lp's own-row box holds every point of the band system, so the box is an
  assumption only on the coordinates without a declared or own-row box.
* `refine_example`: the noisy ray `(1, 1 + 1e-10)` of the rows `z ≤ 0`, `-z ≤ -1e-7` passes the old
  checks and fails the bound with `R = 1e4`; one minimum-norm step gives `(1 + 5e-11, 1 + 5e-11)`,
  a null ray that passes.
-/
import RpoptProofs.Foundations.FarkasAccept

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {ι κ : Type*} [Fintype ι] [Fintype κ]

/-- The bound of `farkas_raw` (`new_ok`, 476) at the band `m` (`margin`, 374): with the clamped
multipliers, `lhs + γ · abs_terms + allow < 0`, `allow = Σ_i |y_i| m (1 + |b_i|)`. -/
def BandAccept (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq] (R : κ → ℝ)
    (m γ : ℝ) (val : ι → ℝ) : Prop :=
  acceptBound A b R (fun i => m * (1 + |b i|)) (clampMult isEq val) +
    γ * absTerms A b R (clampMult isEq val) < 0

/-- **Finding 39's lemma at any band `m`.** An accepted ray excludes every `z` of the box that
satisfies the inequality rows up to `m (1 + |b_i|)` and the equality rows within it. -/
theorem farkas_accept_band (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (val : ι → ℝ) (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {m γ : ℝ} (hγ : 0 ≤ γ)
    (hacc : BandAccept A b isEq R m γ val) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧
      (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + m * (1 + |b i|)) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ m * (1 + |b i|) :=
  farkas_accept_sound A b isEq _ (clampMult_nonneg isEq val) R _
    (mul_nonneg hγ (absTerms_nonneg A b R _ hR)) hacc

/-- **The exact system at any band `m ≥ 0`**: no `z` of the box with `A_I z ≤ b_I`, `A_E z = b_E`. -/
theorem farkas_band_exact (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (val : ι → ℝ) (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ)
    (hacc : BandAccept A b isEq R m γ val) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧ (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i) ∧
      ∀ i, isEq i → (A *ᵥ z) i = b i :=
  farkas_accept_exact A b isEq _ (clampMult_nonneg isEq val) R _
    (fun i => mul_nonneg hm (by positivity)) (mul_nonneg hγ (absTerms_nonneg A b R _ hR)) hacc

/-- The bound grows with the band. -/
theorem acceptBound_mono_t (A : Matrix ι κ ℝ) (b : ι → ℝ) (R : κ → ℝ) {t t' : ι → ℝ}
    (ht : ∀ i, t i ≤ t' i) (y : ι → ℝ) : acceptBound A b R t y ≤ acceptBound A b R t' y := by
  unfold acceptBound
  have : ∑ i, |y i| * t i ≤ ∑ i, |y i| * t' i :=
    Finset.sum_le_sum fun i _ => mul_le_mul_of_nonneg_left (ht i) (abs_nonneg _)
  linarith

/-- **A narrower band accepts more**: a ray accepted at `m'` is accepted at every `m ≤ m'`. -/
theorem band_accept_anti (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (R : κ → ℝ) {m m' γ : ℝ} (hm : m ≤ m') (val : ι → ℝ)
    (hacc : BandAccept A b isEq R m' γ val) : BandAccept A b isEq R m γ val := by
  unfold BandAccept at *
  have := acceptBound_mono_t A b R (t := fun i => m * (1 + |b i|))
    (t' := fun i => m' * (1 + |b i|))
    (fun i => mul_le_mul_of_nonneg_right hm (by positivity)) (clampMult isEq val)
  linarith

/-- **A negative band is unsound.** The row `0 · z ≤ 0` holds at `z = 0`, yet `y = 1` passes the
band-`m` bound for every `m < 0`, every box and every `γ`. -/
theorem farkas_band_neg {m : ℝ} (hm : m < 0) (R : Fin 1 → ℝ) (γ : ℝ) :
    BandAccept (0 : Matrix (Fin 1) (Fin 1) ℝ) 0 (fun _ => False) R m γ 1 ∧
      ∀ i, ((0 : Matrix (Fin 1) (Fin 1) ℝ) *ᵥ 0) i ≤ (0 : Fin 1 → ℝ) i := by
  refine ⟨?_, fun i => by simp⟩
  simp [BandAccept, acceptBound, absTerms, clampMult]
  exact hm

/-! ### The refinement -/

/-- `farkas_accept` (297-314): the ray as given, or, after a marginal refusal with the refinement
on, the ray `refine` returns (`none`: `refine_ray` gave up). `accept` is one `farkas_raw` call. -/
def RetryAccept (accept : (ι → ℝ) → Prop) (marginal refineOn : Prop)
    (refine : (ι → ℝ) → Option (ι → ℝ)) (val : ι → ℝ) : Prop :=
  accept val ∨ (refineOn ∧ marginal ∧ ∃ y', refine val = some y' ∧ accept y')

/-- **The retry adds no acceptance that one call would not prove.** Whatever `refine` is, every
conclusion that each accepted ray proves holds for `farkas_accept`. -/
theorem retry_sound {accept : (ι → ℝ) → Prop} {C : Prop} (hC : ∀ y, accept y → C)
    {marginal refineOn : Prop} {refine : (ι → ℝ) → Option (ι → ℝ)} {val : ι → ℝ}
    (h : RetryAccept accept marginal refineOn refine val) : C := by
  rcases h with h | ⟨_, _, y', _, h⟩
  · exact hC val h
  · exact hC y' h

/-- **lemke-regress's acceptance is sound** at the band `m`, for any refinement procedure and any
old checks `old` (mode 1 asks for `old_ok && new_ok`; soundness uses `new_ok` only). -/
theorem farkas_retry_sound (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {m γ : ℝ} (hγ : 0 ≤ γ) (old : (ι → ℝ) → Prop)
    {marginal refineOn : Prop} (refine : (ι → ℝ) → Option (ι → ℝ)) (val : ι → ℝ)
    (h : RetryAccept (fun y => old y ∧ BandAccept A b isEq R m γ y) marginal refineOn refine val) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧
      (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + m * (1 + |b i|)) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ m * (1 + |b i|) :=
  retry_sound (fun y hy => farkas_accept_band A b isEq y R hR hγ hy.2) h

/-- The same for the exact system, at any band `m ≥ 0`. -/
theorem farkas_retry_exact (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (old : (ι → ℝ) → Prop)
    {marginal refineOn : Prop} (refine : (ι → ℝ) → Option (ι → ℝ)) (val : ι → ℝ)
    (h : RetryAccept (fun y => old y ∧ BandAccept A b isEq R m γ y) marginal refineOn refine val) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧ (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i) ∧
      ∀ i, isEq i → (A *ᵥ z) i = b i :=
  retry_sound (fun y hy => farkas_band_exact A b isEq y R hR hm hγ hy.2) h

/-- **An exact null ray needs no box.** With `y_I ≥ 0`, `yᵀA = 0` (the target of `refine_ray`) and
`b·y + Σ_i |y_i| t_i < 0`, no `z` of any size satisfies the rows within `t`. -/
theorem farkas_null_ray (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (y : ι → ℝ) (hy : ∀ i, ¬ isEq i → 0 ≤ y i) (t : ι → ℝ) (hnull : y ᵥ* A = 0)
    (hneg : y ⬝ᵥ b + ∑ i, |y i| * t i < 0) :
    ¬ ∃ z : κ → ℝ, (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + t i) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ t i := by
  rintro ⟨z, hI, hE⟩
  refine farkas_accept_sound A b isEq y hy (fun k => |z k|) t le_rfl ?_ ⟨z, fun k => le_rfl, hI, hE⟩
  simp only [acceptBound, hnull, Pi.zero_apply, abs_zero, zero_mul, Finset.sum_const_zero,
    add_zero]
  linarith

/-! ### The own-row box of audit-lp -/

/-- A row with one nonzero, at `k`, reads `a_k z_k`. -/
theorem mulVec_one_nonzero [DecidableEq κ] (A : Matrix ι κ ℝ) (i : ι) (k : κ)
    (h : ∀ j, j ≠ k → A i j = 0) (z : κ → ℝ) : (A *ᵥ z) i = A i k * z k := by
  simp only [mulVec, dotProduct]
  exact Finset.sum_eq_single k (fun j _ hj => by rw [h j hj, zero_mul])
    (fun hk => (hk (Finset.mem_univ k)).elim)

theorem own_row_upper {a b t zk : ℝ} (ha : 0 < a) (h : a * zk ≤ b + t) : zk ≤ (b + t) / a := by
  rw [le_div_iff₀ ha]; linarith

theorem own_row_lower {a b t zk : ℝ} (ha : a < 0) (h : a * zk ≤ b + t) : (b + t) / a ≤ zk := by
  rw [div_le_iff_of_neg ha]; linarith

/-- The half-width of `farkas_raw` (444): `max(|lo|, |hi|) / (1 - 1e-9)` covers `[lo, hi]`. -/
theorem own_box_abs {lo hi zk : ℝ} (h1 : lo ≤ zk) (h2 : zk ≤ hi) :
    |zk| ≤ max |lo| |hi| / (1 - 1 / 10 ^ 9) := by
  have hm : |zk| ≤ max |lo| |hi| := by
    rcases le_total 0 zk with h | h
    · rw [abs_of_nonneg h]; exact le_max_of_le_right (h2.trans (le_abs_self _))
    · rw [abs_of_nonpos h]; exact le_max_of_le_left (by linarith [neg_abs_le lo])
  have hpos : (0 : ℝ) < 1 - 1 / 10 ^ 9 := by norm_num
  rw [le_div_iff₀ hpos]
  nlinarith [abs_nonneg zk]

/-- **The own-row box holds every point of the band system.** Two inequality rows with one nonzero
at `k`, one positive (`iu`) and one negative (`il`), bound `z_k` for every `z` that meets them
within the band `t`, by the code's half-width. -/
theorem own_row_box [DecidableEq κ] (A : Matrix ι κ ℝ) (b t : ι → ℝ) (k : κ) (iu il : ι)
    (hu : ∀ j, j ≠ k → A iu j = 0) (hl : ∀ j, j ≠ k → A il j = 0) (hpos : 0 < A iu k)
    (hneg : A il k < 0) (z : κ → ℝ) (hzu : (A *ᵥ z) iu ≤ b iu + t iu)
    (hzl : (A *ᵥ z) il ≤ b il + t il) :
    |z k| ≤ max |(b il + t il) / A il k| |(b iu + t iu) / A iu k| / (1 - 1 / 10 ^ 9) := by
  rw [mulVec_one_nonzero A iu k hu] at hzu
  rw [mulVec_one_nonzero A il k hl] at hzl
  exact own_box_abs (own_row_lower hneg hzl) (own_row_upper hpos hzu)

/-- **The box is an assumption only where no row bounds the coordinate.** If every point of the
band system lies within `R_k` on the coordinates `O` (own-row boxes: `own_row_box`), an accepted ray
excludes every point of the band system that lies within `R_k` on the other coordinates. -/
theorem farkas_band_own (A : Matrix ι κ ℝ) (b : ι → ℝ) (isEq : ι → Prop) [DecidablePred isEq]
    (val : ι → ℝ) (R : κ → ℝ) (hR : ∀ k, 0 ≤ R k) {m γ : ℝ} (hγ : 0 ≤ γ) (O : κ → Prop)
    (hown : ∀ z : κ → ℝ, (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + m * (1 + |b i|)) →
      (∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ m * (1 + |b i|)) → ∀ k, O k → |z k| ≤ R k)
    (hacc : BandAccept A b isEq R m γ val) :
    ¬ ∃ z : κ → ℝ, (∀ k, ¬ O k → |z k| ≤ R k) ∧
      (∀ i, ¬ isEq i → (A *ᵥ z) i ≤ b i + m * (1 + |b i|)) ∧
      ∀ i, isEq i → |(A *ᵥ z) i - b i| ≤ m * (1 + |b i|) := by
  rintro ⟨z, hz, hI, hE⟩
  refine farkas_accept_band A b isEq val R hR hγ hacc ⟨z, fun k => ?_, hI, hE⟩
  by_cases hk : O k
  · exact hown z hI hE k hk
  · exact hz k hk

/-! ### A refusal that the refinement turns into an acceptance -/

/-- Rows `z ≤ 0` and `-z ≤ -1e-7`: empty by `1e-7`. -/
noncomputable def rxA : Matrix (Fin 2) (Fin 1) ℝ := !![1; -1]
noncomputable def rxB : Fin 2 → ℝ := ![0, -(1 / 10 ^ 7)]
/-- A simplex ray with the residual `s = -1e-10`. -/
noncomputable def rxNoisy : Fin 2 → ℝ := ![1, 1 + 1 / 10 ^ 10]
/-- After one minimum-norm step. -/
noncomputable def rxRefined : Fin 2 → ℝ := ![1 + 5 / 10 ^ 11, 1 + 5 / 10 ^ 11]

/-- **The refinement at work.** With `R = 1e4`, the band `1e-9` and `γ = 6e-15`: the noisy ray passes
the old checks and fails the bound (`-1e-7 + 1e-10 · 1e4 > 0`); the minimum-norm step
`y - Mᵀ (M Mᵀ)⁻¹ M y` (here `M = (1, -1)`) gives a null ray that passes it. -/
theorem refine_example :
    oldAccept rxA rxB rxNoisy 1 ∧
      ¬ BandAccept rxA rxB (fun _ => False) ![10 ^ 4] (1 / 10 ^ 9) (6 / 10 ^ 15) rxNoisy ∧
      rxRefined = (fun i => rxNoisy i - (rxNoisy ᵥ* rxA) 0 / 2 * rxA i 0) ∧
      rxRefined ᵥ* rxA = 0 ∧
      BandAccept rxA rxB (fun _ => False) ![10 ^ 4] (1 / 10 ^ 9) (6 / 10 ^ 15) rxRefined := by
  refine ⟨⟨?_, ?_, ?_⟩, ?_, ?_, ?_, ?_⟩
  · intro i; fin_cases i <;> norm_num [rxNoisy, Fin.sum_univ_two]
  · intro k; fin_cases k
    norm_num [rxA, rxNoisy, Matrix.vecMul, dotProduct, Fin.sum_univ_two]
  · norm_num [rxB, rxNoisy, dotProduct, Fin.sum_univ_two]
  · norm_num [BandAccept, acceptBound, absTerms, clampMult, rxA, rxB, rxNoisy, Matrix.vecMul,
      dotProduct, Fin.sum_univ_two]
  · funext i; fin_cases i <;>
      norm_num [rxA, rxNoisy, rxRefined, Matrix.vecMul, dotProduct, Fin.sum_univ_two]
  · funext k; fin_cases k
    norm_num [rxA, rxRefined, Matrix.vecMul, dotProduct, Fin.sum_univ_two]
  · norm_num [BandAccept, acceptBound, absTerms, clampMult, rxA, rxB, rxRefined, Matrix.vecMul,
      dotProduct, Fin.sum_univ_two]

end Rpopt
