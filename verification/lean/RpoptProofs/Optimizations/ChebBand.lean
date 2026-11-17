/-
The band `1e-12` of the Chebyshev LP (lemke-regress, merged at 3c36839; lines at d9d8382):
`utils::chebyshev_ball` (utils.rs 17-41) solves `max r` over `A x + ‖A_i‖ r ≤ b`, `-r ≤ 0` with the
Farkas band `set_cheb_margin` (9-13, default 1e-12, clamped to a finite `m ≥ 0`) instead of 1e-9.

* `chebA`, `chebB`, `chebPt`, `cheb_row_some`, `cheb_row_none`: the LP's rows on `(x, r)`.
* `cheb_band_empty`: an accepted ray at any band `m ≥ 0` leaves the rows `e x ≤ f` no point in the
  box; `cheb_band_loosened`: not even after loosening row `i` by `m (1 + |f_i|) + m w_i`.
* `no_ball_of_empty`, `cheb_infeasible_no_ball`: then no ball of radius above any `τ ≥ 0`.
* The walk. `reach_drop_branches` (from `reach_mixed_facets`), `reach_drop_eq`: dropping branches
  that the thresholded adjacency does not keep changes the explored set in no way;
  `walk_drop_sound`: the walk's drop rule (`Infeasible`, or a solved radius at most `τ`) drops only
  such branches. Nothing is claimed in `Seen` on a drop, so only `LoopStep.pop` is concerned.
* The builder. `cheb_infeasible_not_region`, `cheb_infeasible_refused_step`: the cold LP's
  `Infeasible` under the active-set law, now a final `Empty`, refuses a non-region by the builder's
  rule, a `refused` step of `LoopStep`.
-/
import RpoptProofs.Foundations.FarkasRefine
import RpoptProofs.Optimizations.FacetPair
import RpoptProofs.Optimizations.MixedSearch

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

variable {ι κ : Type*} [Fintype ι] [Fintype κ]

/-- The rows of the Chebyshev LP on `(x, r)` (`none` is the radius): `e_i x + w_i r ≤ f_i`
(`w_i = ‖e_i‖`, 28) and `-r ≤ 0` (30). -/
def chebA (e : ι → κ → ℝ) (w : ι → ℝ) : Matrix (Option ι) (Option κ) ℝ := fun i k =>
  match i, k with
  | some i, some k => e i k
  | some i, none => w i
  | none, some _ => 0
  | none, none => -1

/-- The right-hand side `(f, 0)`. -/
def chebB (f : ι → ℝ) : Option ι → ℝ
  | some i => f i
  | none => 0

/-- The point `(x, r)`. -/
def chebPt (x : κ → ℝ) (r : ℝ) : Option κ → ℝ
  | some k => x k
  | none => r

theorem cheb_row_some (e : ι → κ → ℝ) (w : ι → ℝ) (x : κ → ℝ) (r : ℝ) (i : ι) :
    (chebA e w *ᵥ chebPt x r) (some i) = e i ⬝ᵥ x + w i * r := by
  simp only [mulVec, dotProduct, Fintype.sum_option, chebA, chebPt]
  ring

theorem cheb_row_none (e : ι → κ → ℝ) (w : ι → ℝ) (x : κ → ℝ) (r : ℝ) :
    (chebA e w *ᵥ chebPt x r) none = -r := by
  simp [mulVec, dotProduct, Fintype.sum_option, chebA, chebPt]

/-- **An `Infeasible` Chebyshev LP at any band `m ≥ 0`.** If a ray passes the bound on the LP's rows,
the rows `e x ≤ f` have no point `x` with `|x_k| ≤ R_k` (the radius `0` is in the box). -/
theorem cheb_band_empty (e : ι → κ → ℝ) (w f : ι → ℝ) (R : Option κ → ℝ) (hR : ∀ k, 0 ≤ R k)
    {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (val : Option ι → ℝ)
    (hacc : BandAccept (chebA e w) (chebB f) (fun _ => False) R m γ val) :
    ¬ ∃ x : κ → ℝ, (∀ k, |x k| ≤ R (some k)) ∧ ∀ i, e i ⬝ᵥ x ≤ f i := by
  rintro ⟨x, hx, hrows⟩
  refine farkas_band_exact (chebA e w) (chebB f) (fun _ => False) val R hR hm hγ hacc
    ⟨chebPt x 0, fun k => ?_, fun i _ => ?_, fun i h => h.elim⟩
  · cases k with
    | none => simpa [chebPt] using hR none
    | some k => exact hx k
  · cases i with
    | none => rw [cheb_row_none]; simp [chebB]
    | some i => rw [cheb_row_some]; simpa [chebB] using hrows i

/-- **What the band claims on the facet rows.** The same ray leaves no point even after row `i` is
loosened by `m (1 + |f_i|) + m w_i` (the radius `-m` is allowed by the band of `-r ≤ 0`). -/
theorem cheb_band_loosened (e : ι → κ → ℝ) (w f : ι → ℝ) (R : Option κ → ℝ) (hR : ∀ k, 0 ≤ R k)
    {m γ : ℝ} (hm0 : 0 ≤ m) (hm : m ≤ R none) (hγ : 0 ≤ γ) (val : Option ι → ℝ)
    (hacc : BandAccept (chebA e w) (chebB f) (fun _ => False) R m γ val) :
    ¬ ∃ x : κ → ℝ, (∀ k, |x k| ≤ R (some k)) ∧
      ∀ i, e i ⬝ᵥ x ≤ f i + m * (1 + |f i|) + m * w i := by
  rintro ⟨x, hx, hrows⟩
  refine farkas_accept_band (chebA e w) (chebB f) (fun _ => False) val R hR hγ hacc
    ⟨chebPt x (-m), fun k => ?_, fun i _ => ?_, fun i h => h.elim⟩
  · cases k with
    | none => simpa [chebPt, abs_of_nonneg hm0] using hm
    | some k => exact hx k
  · cases i with
    | none => rw [cheb_row_none]; simp [chebB]
    | some i =>
      rw [cheb_row_some]
      have := hrows i
      simp only [chebB]
      linarith

/-- A ball of radius above `τ` in the rows `e_i x + w_i r ≤ f_i` (the Chebyshev LP's rows). -/
def HasBallW (e : ι → κ → ℝ) (w f : ι → ℝ) (τ : ℝ) : Prop :=
  ∃ c : κ → ℝ, ∃ r : ℝ, τ < r ∧ ∀ i, e i ⬝ᵥ c + w i * r ≤ f i

/-- Unit rows (the builder's, normalised): `HasBallW` with `w = 1` is `HasBallAbove`. -/
theorem hasBallW_one (e : ι → κ → ℝ) (f : ι → ℝ) (τ : ℝ) :
    HasBallW e (fun _ => 1) f τ ↔ HasBallAbove e f τ := by
  simp [HasBallW, HasBallAbove]

/-- Rows without a point have no ball above any `τ ≥ 0` (`w ≥ 0`). -/
theorem no_ball_of_empty {e : ι → κ → ℝ} {w f : ι → ℝ} (hw : ∀ i, 0 ≤ w i) {τ : ℝ} (hτ : 0 ≤ τ)
    (hempty : ¬ ∃ x : κ → ℝ, ∀ i, e i ⬝ᵥ x ≤ f i) : ¬ HasBallW e w f τ := by
  rintro ⟨c, r, hr, hrows⟩
  refine hempty ⟨c, fun i => ?_⟩
  have := hrows i
  nlinarith [hw i]

/-- **An `Infeasible` Chebyshev LP leaves no ball above any `τ ≥ 0`**, when every point of the rows
lies in the box (finding 39's assumption). -/
theorem cheb_infeasible_no_ball (e : ι → κ → ℝ) (w f : ι → ℝ) (hw : ∀ i, 0 ≤ w i)
    (R : Option κ → ℝ) (hR : ∀ k, 0 ≤ R k)
    (hbox : ∀ x : κ → ℝ, (∀ i, e i ⬝ᵥ x ≤ f i) → ∀ k, |x k| ≤ R (some k))
    {m γ τ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (hτ : 0 ≤ τ) (val : Option ι → ℝ)
    (hacc : BandAccept (chebA e w) (chebB f) (fun _ => False) R m γ val) : ¬ HasBallW e w f τ :=
  no_ball_of_empty hw hτ fun ⟨x, hx⟩ => cheb_band_empty e w f R hR hm hγ val hacc ⟨x, hbox x hx, hx⟩

/-! ### The walk: an `Infeasible` sub-facet is no branch -/

/-- **Dropping branches that the adjacency does not keep loses nothing.** `nbr x F y`: the search
returns `y` through branch `F` of `x`; it does so only for branches with `K x F` (the thresholded
adjacency: a ball above `τ` in the piece). A rule that drops only branches without `K` explores
at least what the search explores, and only regions of `G`. The case `cand = ∅` of
`reach_mixed_facets`. -/
theorem reach_drop_branches {α φ : Type*} {nbr : α → φ → α → Prop} {G : Set α} {s : α}
    (K drop : α → φ → Prop) [∀ x F, Decidable (drop x F)]
    (hnbr : ∀ x F y, nbr x F y → K x F) (hdrop : ∀ x F, drop x F → ¬ K x F)
    (hFG : ∀ x F y, nbr x F y → y ∈ G) (hs : s ∈ G) :
    Reach (fun x y => ∃ F, nbr x F y) s ⊆
        Reach (fun x y => ∃ F, if drop x F then False else nbr x F y) s ∧
      Reach (fun x y => ∃ F, if drop x F then False else nbr x F y) s ⊆ G :=
  reach_mixed_facets drop (cand := fun _ _ _ => False)
    (fun x F y hd hn => hdrop x F hd (hnbr x F y hn)) hFG (fun _ _ _ h => h.elim) hs

/-- The two explored sets are equal. -/
theorem reach_drop_eq {α φ : Type*} {nbr : α → φ → α → Prop} (s : α)
    (K drop : α → φ → Prop) [∀ x F, Decidable (drop x F)]
    (hnbr : ∀ x F y, nbr x F y → K x F) (hdrop : ∀ x F, drop x F → ¬ K x F) :
    Reach (fun x y => ∃ F, if drop x F then False else nbr x F y) s =
      Reach (fun x y => ∃ F, nbr x F y) s := by
  have hrel : (fun x y => ∃ F, if drop x F then False else nbr x F y) =
      fun x y => ∃ F, nbr x F y := by
    funext x y
    refine propext ⟨fun ⟨F, h⟩ => ?_, fun ⟨F, h⟩ => ⟨F, ?_⟩⟩
    · by_cases hd : drop x F
      · simp only [hd, ↓reduceIte] at h
      · simp only [hd, ↓reduceIte] at h; exact ⟨F, h⟩
    · have hd : ¬ drop x F := fun hd => hdrop x F hd (hnbr x F y h)
      simp only [hd, ↓reduceIte]; exact h
  rw [hrel]

/-- **The walk's drop rule drops only branches without a ball above `τ`** (mplcp.rs 1367-1383, and
the members of `rank1_members_flat`, 2808-2831): an `Infeasible` LP at a band `m ≥ 0` (with the box
holding the piece), or a solved radius `r* ≤ τ` that bounds every ball (the LP oracle). -/
theorem walk_drop_sound (e : ι → κ → ℝ) (w f : ι → ℝ) (hw : ∀ i, 0 ≤ w i)
    (R : Option κ → ℝ) (hR : ∀ k, 0 ≤ R k)
    (hbox : ∀ x : κ → ℝ, (∀ i, e i ⬝ᵥ x ≤ f i) → ∀ k, |x k| ≤ R (some k))
    {m γ τ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (hτ : 0 ≤ τ)
    (hdrop : (∃ val, BandAccept (chebA e w) (chebB f) (fun _ => False) R m γ val) ∨
      ∃ rstar, rstar ≤ τ ∧ ∀ c r, (∀ i, e i ⬝ᵥ c + w i * r ≤ f i) → r ≤ rstar) :
    ¬ HasBallW e w f τ := by
  rcases hdrop with ⟨val, hacc⟩ | ⟨rstar, hle, hmax⟩
  · exact cheb_infeasible_no_ball e w f hw R hR hbox hm hγ hτ val hacc
  · rintro ⟨c, r, hr, hrows⟩
    linarith [hmax c r hrows]

/-! ### The builder: a final `Empty` refuses a non-region -/

variable {π : Type*} [Fintype π]

/-- **The cold LP's `Infeasible` under the active-set law refuses a non-region** (mplcp_build.rs
392-407). `Rg`: the sets whose rows (unit rows, normalised at 260-266) have a ball above the
builder's threshold `T ≥ 0` (`THIN_RADIUS` times the radius unit). -/
theorem cheb_infeasible_not_region {α : Type*} (rows : α → (ι → π → ℝ) × (ι → ℝ)) (Rg : Set α)
    {T : ℝ} (hT : 0 ≤ T) (hRg : ∀ y ∈ Rg, HasBallAbove (rows y).1 (rows y).2 T) (y : α)
    (Rb : Option π → ℝ) (hRb : ∀ k, 0 ≤ Rb k)
    (hbox : ∀ x : π → ℝ, (∀ i, (rows y).1 i ⬝ᵥ x ≤ (rows y).2 i) → ∀ k, |x k| ≤ Rb (some k))
    {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (val : Option ι → ℝ)
    (hacc : BandAccept (chebA (rows y).1 (fun _ => 1)) (chebB (rows y).2) (fun _ => False) Rb m γ
      val) : y ∉ Rg := fun hy =>
  cheb_infeasible_no_ball (rows y).1 (fun _ => 1) (rows y).2 (fun _ => zero_le_one) Rb hRb hbox hm hγ
    hT val hacc ((hasBallW_one _ _ _).2 (hRg y hy))

/-- **The final `Empty` is a `refused` step of the loop** (finding 29), so `release_complete` and
`built_eq_reach_iff` hold on every run that takes it. -/
theorem cheb_infeasible_refused_step {α : Type*} [DecidableEq α] {adj : α → α → Prop} {Rg : Set α}
    {L : ℕ} (rows : α → (ι → π → ℝ) × (ι → ℝ)) {T : ℝ} (hT : 0 ≤ T)
    (hRg : ∀ y ∈ Rg, HasBallAbove (rows y).1 (rows y).2 T) (σ : LoopState α) (y x : α)
    (hb : σ.busy y = some x) (Rb : Option π → ℝ) (hRb : ∀ k, 0 ≤ Rb k)
    (hbox : ∀ x : π → ℝ, (∀ i, (rows y).1 i ⬝ᵥ x ≤ (rows y).2 i) → ∀ k, |x k| ≤ Rb (some k))
    {m γ : ℝ} (hm : 0 ≤ m) (hγ : 0 ≤ γ) (val : Option ι → ℝ)
    (hacc : BandAccept (chebA (rows y).1 (fun _ => 1)) (chebB (rows y).2) (fun _ => False) Rb m γ
      val) :
    LoopStep adj Rg L σ
      { σ with
        tries := Function.update σ.tries y 0
        builds := Function.update σ.builds y (σ.builds y + 1)
        busy := Function.update σ.busy y none } :=
  LoopStep.refused σ y x hb (cheb_infeasible_not_region rows Rg hT hRg y Rb hRb hbox hm hγ val hacc)

end Rpopt
