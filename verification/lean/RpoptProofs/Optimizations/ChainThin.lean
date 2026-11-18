/-
Round 35: chain-thin (merged at 507f59cc; bit 2 of `MPLCP_CHAIN_THIN`, the default). `certify`
(boxlp.rs 646-711) used to accept a box-chain bound only when its certified gap `g` was at most the cap
`1e-6 (1 + |sg x_k|)`. With bit 2 a gap above the cap is accepted as `min(g, outer_g)`, where `outer_g` is
the distance from `x_k` to the outer box on the objective's side, clamped at 0.

* `certGap_sound`: the code's gap, indexed by basis position (`T i` the row at position `i`, any
  multipliers `y`, the residual recomputed from the rows), bounds `sg x'_k - sg x_k` for every `x'` of the
  outer box that satisfies the basis rows. No vertex, feasibility or optimality of `x` enters (it is
  `box_gap_certified` on the basis rows). `certGap_nonneg`.
* `outerGap_sound`: `sg x'_k ≤ sg x_k + outer_g` for every `x'` of the outer box, for both signs;
  `outerGap_nonneg`; `outer_unclamped_sound`: the clamp at 0 is not needed for this bound.
* `accept`, `accept_cases`, `accept_bound`, `certify_sound`, `certify_hi`, `certify_lo`: the decision of
  `certify`; every gap it returns, with bit 2 or without, bounds the polytope in the outer box.
* `accept_old`, `accept_slack`, `accept_le_gap`, `accept_nonneg`, `accept_bit2`: without bit 2 it is
  the old rule; the slack check is unchanged; the returned gap is at most `g` and nonnegative; with bit 2
  only the slack check refuses.
* `engineL_le`, `engineGap_sound`, `engine_outer_sound`: `engine_bound` (boxlp.rs 297-333), modes 1 and
  2, bounds the polytope in the outer box for any engine multipliers (the fallback objectives of the
  chain).
* `widened_contains`: the box `box_chain_cut` returns (boxlp.rs 1031-1035) contains the region.
* `le_boxMax`, `reject_strict`: `reject_by` (mplcp_build.rs 765) rejects only rows that are strictly slack
  on every point of a box.
* `drop_slack_rows`: rows strictly slack on a nonempty polyhedron can all be dropped at once without
  changing it. `live_eq_region`: the polytope the chain bounds (the rows the outer box kept) is the
  region, so the outer box contains it.
* `screen_sound`, `chain_thin_screen`: the rows `lp_path` keeps describe the region.
* `start_check_feasible`: bit 1's completed start is accepted only when every row holds within the
  margin.
-/
import RpoptProofs.Optimizations.BoxChain

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace ChainThin

variable {m κ ι : Type*} [Fintype m] [Fintype κ] [Fintype ι]

/-- The outer box `[lo, hi]` (the propagated parameter box `blo`, `bhi` of `lp_path`). -/
def InBox (lo hi x : κ → ℝ) : Prop := ∀ q, lo q ≤ x q ∧ x q ≤ hi q

/-- The polyhedron `{x : A x ≤ b}`. -/
def InP (A : Matrix m κ ℝ) (b : m → ℝ) (x : κ → ℝ) : Prop := ∀ j, (A *ᵥ x) j ≤ b j

/-- `D_q` of `certify` (boxlp.rs 667-668): `max(|x_q - lo_q|, |hi_q - x_q|)`. -/
noncomputable def ext (lo hi x : κ → ℝ) (q : κ) : ℝ := max |x q - lo q| |hi q - x q|

theorem ext_nonneg (lo hi x : κ → ℝ) (q : κ) : 0 ≤ ext lo hi x q :=
  le_max_of_le_left (abs_nonneg _)

variable [DecidableEq κ]

/-! ### The certified gap of `certify`, in the code's indexing -/

/-- The residual of `certify` (boxlp.rs 680-686): `r_q = sg [q = k] - Σ_i y_i a_{T_i q}`. -/
def resid (A : Matrix m κ ℝ) (T : ι → m) (y : ι → ℝ) (k : κ) (sg : ℝ) (q : κ) : ℝ :=
  (Pi.single k sg : κ → ℝ) q - ∑ i, y i * A (T i) q

/-- The gap `g` of `certify` (boxlp.rs 669-686), summed over the basis positions `i` with rows `T i`:
`Σ_{y_i ≥ 0} y_i |b_{T_i} - a_{T_i} · x| + Σ_{y_i < 0} |y_i| Σ_q |a_{T_i q}| D_q + Σ_q |r_q| D_q`. -/
noncomputable def certGap (A : Matrix m κ ℝ) (b : m → ℝ) (T : ι → m) (y : ι → ℝ) (k : κ) (sg : ℝ)
    (lo hi x : κ → ℝ) : ℝ :=
  (∑ i, if 0 ≤ y i then y i * |b (T i) - (A *ᵥ x) (T i)|
      else |y i| * ∑ q, |A (T i) q| * ext lo hi x q) +
    ∑ q, |resid A T y k sg q| * ext lo hi x q

theorem certGap_nonneg (A : Matrix m κ ℝ) (b : m → ℝ) (T : ι → m) (y : ι → ℝ) (k : κ) (sg : ℝ)
    (lo hi x : κ → ℝ) : 0 ≤ certGap A b T y k sg lo hi x := by
  unfold certGap
  refine add_nonneg (Finset.sum_nonneg fun i _ => ?_)
    (Finset.sum_nonneg fun q _ => mul_nonneg (abs_nonneg _) (ext_nonneg _ _ _ _))
  split_ifs with hy
  · exact mul_nonneg hy (abs_nonneg _)
  · exact mul_nonneg (abs_nonneg _)
      (Finset.sum_nonneg fun q _ => mul_nonneg (abs_nonneg _) (ext_nonneg _ _ _ _))

/-- **The gap of `certify` is valid for any basis, any multipliers and any point.** Every `x'` of the
outer box that satisfies the basis rows `a_{T_i} · x' ≤ b_{T_i}` has `sg x'_k ≤ sg x_k + g`. The point `x`
need not be a vertex (`b_T - A_T x` enters through its absolute value), feasible, or optimal; `y` may have
any signs and the residual any size. So a large `g` (bit 2) is a weak bound, not a wrong one. -/
theorem certGap_sound (A : Matrix m κ ℝ) (b : m → ℝ) (T : ι → m) (y : ι → ℝ) (k : κ) (sg : ℝ)
    {lo hi x x' : κ → ℝ} (hT : ∀ i, (A *ᵥ x') (T i) ≤ b (T i)) (hbox : InBox lo hi x') :
    sg * x' k ≤ sg * x k + certGap A b T y k sg lo hi x := by
  have hc : y ᵥ* A.submatrix T id + (fun q => resid A T y k sg q) = Pi.single k sg := by
    funext q
    simp only [Pi.add_apply, vecMul, dotProduct, submatrix_apply, id, resid]
    ring
  have h := box_gap_certified (A := A.submatrix T id) (b := b ∘ T) (lo := lo) (hi := hi) (x := x) hc
    (x' := x') (fun i => hT i) hbox
  rw [single_dotProduct, single_dotProduct] at h
  exact h

/-! ### The outer gap -/

/-- `outer_g` of `certify` (boxlp.rs 696): `hi_k - x_k` for a maximum (`sg > 0`), `x_k - lo_k` for a
minimum, clamped at 0. -/
noncomputable def outerGap (lo hi x : κ → ℝ) (k : κ) (sg : ℝ) : ℝ :=
  max (if 0 < sg then hi k - x k else x k - lo k) 0

theorem outerGap_nonneg (lo hi x : κ → ℝ) (k : κ) (sg : ℝ) : 0 ≤ outerGap lo hi x k sg :=
  le_max_right _ _

/-- The outer gap before the clamp already bounds the box: the clamp at 0 is not what makes it valid
(it keeps the returned gap nonnegative, so the accepted point stays inside its own widened bound). -/
theorem outer_unclamped_sound {lo hi x x' : κ → ℝ} {k : κ} {sg : ℝ} (hsg : sg = 1 ∨ sg = -1)
    (hbox : InBox lo hi x') :
    sg * x' k ≤ sg * x k + (if 0 < sg then hi k - x k else x k - lo k) := by
  obtain ⟨h1, h2⟩ := hbox k
  rcases hsg with rfl | rfl
  · simp only [one_pos, ↓reduceIte]; linarith
  · have hn : ¬ (0 : ℝ) < -1 := by norm_num
    simp only [hn, ↓reduceIte]; linarith

/-- **The outer gap is valid**, for both signs: every `x'` of the outer box has
`sg x'_k ≤ sg x_k + outer_g`, wherever `x` lies (inside the box or not). -/
theorem outerGap_sound {lo hi x x' : κ → ℝ} {k : κ} {sg : ℝ} (hsg : sg = 1 ∨ sg = -1)
    (hbox : InBox lo hi x') : sg * x' k ≤ sg * x k + outerGap lo hi x k sg := by
  have := outer_unclamped_sound (x := x) (k := k) hsg hbox
  have : (if 0 < sg then hi k - x k else x k - lo k) ≤ outerGap lo hi x k sg := le_max_left _ _
  linarith

/-! ### The decision of `certify` -/

/-- The decision of `certify` (boxlp.rs 646-711) in exact arithmetic. `ok`: every recomputed slack is at
least `-1e-8 (1 + |b_j|)` (657-665); `cap`: `1e-6 (1 + |sg x_k|)` (687); `bit2`: bit 2 of `chain_thin`
(695-701). A gap within the cap is returned as is; above it, with bit 2, as `min(g, outer_g)`. The code's
further conditions `!g.is_nan()` and `outer_g.is_finite()` hold for real numbers. -/
noncomputable def accept (bit2 ok : Bool) (g cap og : ℝ) : Option ℝ :=
  if ok then (if g ≤ cap then some g else if bit2 then some (min g og) else none) else none

theorem accept_cases {bit2 ok : Bool} {g cap og v : ℝ} (h : accept bit2 ok g cap og = some v) :
    ok = true ∧ (v = g ∨ (bit2 = true ∧ v = min g og)) := by
  unfold accept at h
  split_ifs at h with hok hg hb <;> simp only [Option.some.injEq] at h
  · exact ⟨hok, Or.inl h.symm⟩
  · exact ⟨hok, Or.inr ⟨hb, h.symm⟩⟩

/-- Any quantity bounded by both `g` and `outer_g` is bounded by the returned gap. -/
theorem accept_bound {bit2 ok : Bool} {g cap og v a : ℝ} (h : accept bit2 ok g cap og = some v)
    (hg : a ≤ g) (ho : a ≤ og) : a ≤ v := by
  rcases (accept_cases h).2 with rfl | ⟨_, rfl⟩
  · exact hg
  · exact le_min hg ho

/-- Without bit 2 the decision is the old rule: the slack check and the cap. -/
theorem accept_old (ok : Bool) (g cap og : ℝ) :
    accept false ok g cap og = if ok = true ∧ g ≤ cap then some g else none := by
  unfold accept
  cases ok <;> by_cases hg : g ≤ cap <;> simp [hg]

/-- The slack check is not relaxed: nothing is accepted when a slack is below the margin. -/
theorem accept_slack {bit2 ok : Bool} {g cap og v : ℝ} (h : accept bit2 ok g cap og = some v) :
    ok = true := (accept_cases h).1

/-- The returned gap is never larger than the certified gap. -/
theorem accept_le_gap {bit2 ok : Bool} {g cap og v : ℝ} (h : accept bit2 ok g cap og = some v) :
    v ≤ g := by
  rcases (accept_cases h).2 with rfl | ⟨_, rfl⟩
  · exact le_rfl
  · exact min_le_left _ _

theorem accept_nonneg {bit2 ok : Bool} {g cap og v : ℝ} (h : accept bit2 ok g cap og = some v)
    (hg : 0 ≤ g) (ho : 0 ≤ og) : 0 ≤ v := accept_bound h hg ho

/-- With bit 2, a point that passes the slack check is always accepted. -/
theorem accept_bit2 (g cap og : ℝ) :
    accept true true g cap og = some (if g ≤ cap then g else min g og) := by
  unfold accept
  by_cases hg : g ≤ cap <;> simp [hg]

/-- **Every gap `certify` returns is valid** (bit 2 on or off). For any basis rows `T`, multipliers `y`
and point `x`, every `x'` of the outer box that satisfies the basis rows has `sg x'_k ≤ sg x_k + v`. -/
theorem certify_sound (A : Matrix m κ ℝ) (b : m → ℝ) (T : ι → m) (y : ι → ℝ) {k : κ} {sg : ℝ}
    (hsg : sg = 1 ∨ sg = -1) {lo hi x : κ → ℝ} {bit2 ok : Bool} {cap v : ℝ}
    (h : accept bit2 ok (certGap A b T y k sg lo hi x) cap (outerGap lo hi x k sg) = some v)
    {x' : κ → ℝ} (hT : ∀ i, (A *ᵥ x') (T i) ≤ b (T i)) (hbox : InBox lo hi x') :
    sg * x' k ≤ sg * x k + v := by
  have h1 := certGap_sound A b T y k sg (x := x) hT hbox
  have h2 := outerGap_sound (x := x) (k := k) hsg hbox
  have := accept_bound h (a := sg * x' k - sg * x k) (by linarith) (by linarith)
  linarith

/-- A maximum (`sg = 1`) accepted by `certify` bounds every point of the polytope in the outer box:
`x'_k ≤ x_k + v`, the upper end of the box `box_chain_cut` returns (boxlp.rs 1034). -/
theorem certify_hi {A : Matrix m κ ℝ} {b : m → ℝ} (T : ι → m) (y : ι → ℝ) {k : κ}
    {lo hi x : κ → ℝ} {bit2 ok : Bool} {cap v : ℝ}
    (h : accept bit2 ok (certGap A b T y k 1 lo hi x) cap (outerGap lo hi x k 1) = some v)
    {x' : κ → ℝ} (hP : InP A b x') (hbox : InBox lo hi x') : x' k ≤ x k + v := by
  have := certify_sound A b T y (Or.inl rfl) h (fun i => hP (T i)) hbox
  linarith

/-- A minimum (`sg = -1`) accepted by `certify`: `x_k - v ≤ x'_k`, the lower end (boxlp.rs 1033). -/
theorem certify_lo {A : Matrix m κ ℝ} {b : m → ℝ} (T : ι → m) (y : ι → ℝ) {k : κ}
    {lo hi x : κ → ℝ} {bit2 ok : Bool} {cap v : ℝ}
    (h : accept bit2 ok (certGap A b T y k (-1) lo hi x) cap (outerGap lo hi x k (-1)) = some v)
    {x' : κ → ℝ} (hP : InP A b x') (hbox : InBox lo hi x') : x k - v ≤ x' k := by
  have := certify_sound A b T y (Or.inr rfl) h (fun i => hP (T i)) hbox
  linarith

/-! ### The engine's bound (`engine_bound`, the chain's fallback objectives) -/

/-- `D'_q` of `engine_bound` (boxlp.rs 326): `max(x_q - lo_q, hi_q - x_q, 0)`. -/
noncomputable def extE (lo hi x : κ → ℝ) (q : κ) : ℝ := max (max (x q - lo q) (hi q - x q)) 0

theorem abs_sub_le_extE {lo hi x x' : κ → ℝ} {q : κ} (h1 : lo q ≤ x' q) (h2 : x' q ≤ hi q) :
    |x' q - x q| ≤ extE lo hi x q := by
  unfold extE
  rw [abs_le]
  constructor
  · have := le_max_left (x q - lo q) (hi q - x q)
    have := le_max_left (max (x q - lo q) (hi q - x q)) 0
    linarith
  · have := le_max_right (x q - lo q) (hi q - x q)
    have := le_max_left (max (x q - lo q) (hi q - x q)) 0
    linarith

/-- The engine's multipliers clamped at 0 (boxlp.rs 315). -/
noncomputable def yPos (y : m → ℝ) : m → ℝ := fun i => max (y i) 0

/-- `r = c + Eᵀ y⁺` with `c = -sg e_k` the minimised objective (boxlp.rs 302, 312-323). -/
noncomputable def residE (E : Matrix m κ ℝ) (y : m → ℝ) (k : κ) (sg : ℝ) : κ → ℝ :=
  Pi.single k (-sg) + yPos y ᵥ* E

/-- `L = -y⁺ · f + r · x - Σ_q |r_q| D'_q` (boxlp.rs 311-327; the loop at 324-327 is this sum). -/
noncomputable def engineL (E : Matrix m κ ℝ) (F y : m → ℝ) (k : κ) (sg : ℝ) (lo hi x : κ → ℝ) : ℝ :=
  -(yPos y ⬝ᵥ F) + residE E y k sg ⬝ᵥ x - ∑ q, |residE E y k sg q| * extE lo hi x q

/-- **The engine's lower bound holds for any multipliers**: every `x'` of the polytope in the outer box
has `-sg x'_k ≥ L`. Neither the engine's optimality nor the signs of its `y` enter (`y` is clamped). -/
theorem engineL_le {E : Matrix m κ ℝ} {F : m → ℝ} (y : m → ℝ) (k : κ) (sg : ℝ) {lo hi x x' : κ → ℝ}
    (hP : InP E F x') (hbox : InBox lo hi x') : engineL E F y k sg lo hi x ≤ -sg * x' k := by
  set r := residE E y k sg with hr
  have hsplit : r ⬝ᵥ x' = -sg * x' k + yPos y ⬝ᵥ (E *ᵥ x') := by
    rw [hr, residE, add_dotProduct, single_dotProduct, dotProduct_mulVec]
  have hy : yPos y ⬝ᵥ (E *ᵥ x') ≤ yPos y ⬝ᵥ F := by
    simp only [dotProduct]
    exact Finset.sum_le_sum fun i _ => mul_le_mul_of_nonneg_left (hP i) (le_max_right _ _)
  have hres : r ⬝ᵥ x - ∑ q, |r q| * extE lo hi x q ≤ r ⬝ᵥ x' := by
    have : r ⬝ᵥ x - r ⬝ᵥ x' ≤ ∑ q, |r q| * extE lo hi x q := by
      rw [← dotProduct_sub]
      simp only [dotProduct]
      refine Finset.sum_le_sum fun q _ => ?_
      have hq := abs_sub_le_extE (x := x) (hbox q).1 (hbox q).2
      have : r q * (x - x') q ≤ |r q| * |x' q - x q| := by
        rw [Pi.sub_apply, abs_sub_comm (x' q) (x q), ← abs_mul]
        exact le_abs_self _
      exact this.trans (mul_le_mul_of_nonneg_left hq (abs_nonneg _))
    linarith
  unfold engineL
  rw [← hr]
  linarith

/-- The gap of `engine_bound` in mode 1 (default): `min(max(-L - sg x_k, 0), outer_g)` (boxlp.rs 331). -/
noncomputable def engineGap (E : Matrix m κ ℝ) (F y : m → ℝ) (k : κ) (sg : ℝ) (lo hi x : κ → ℝ) : ℝ :=
  min (max (-(engineL E F y k sg lo hi x) - sg * x k) 0) (outerGap lo hi x k sg)

/-- **`engine_bound`, mode 1, is valid**: every `x'` of the polytope in the outer box has
`sg x'_k ≤ sg x_k + g`, for any engine point `x` and multipliers `y`. -/
theorem engineGap_sound {E : Matrix m κ ℝ} {F : m → ℝ} (y : m → ℝ) {k : κ} {sg : ℝ}
    (hsg : sg = 1 ∨ sg = -1) {lo hi x x' : κ → ℝ} (hP : InP E F x') (hbox : InBox lo hi x') :
    sg * x' k ≤ sg * x k + engineGap E F y k sg lo hi x := by
  have h1 := engineL_le y k sg (x := x) hP hbox
  have h2 := outerGap_sound (x := x) (k := k) hsg hbox
  have h3 : sg * x' k - sg * x k ≤ max (-(engineL E F y k sg lo hi x) - sg * x k) 0 :=
    le_max_of_le_left (by linarith)
  have := le_min h3 (show sg * x' k - sg * x k ≤ outerGap lo hi x k sg by linarith)
  unfold engineGap
  linarith

/-- `engine_bound`, mode 2: the outer gap alone (boxlp.rs 308-310). -/
theorem engine_outer_sound {lo hi x x' : κ → ℝ} {k : κ} {sg : ℝ} (hsg : sg = 1 ∨ sg = -1)
    (hbox : InBox lo hi x') : sg * x' k ≤ sg * x k + outerGap lo hi x k sg :=
  outerGap_sound hsg hbox

/-! ### The widened box of `box_chain_cut` -/

/-- The lower end of the returned box (boxlp.rs 1033): `p_k - g_k` for a solved minimum, the outer bound
for an objective the box cut left out. -/
def widenLo (got : κ → Bool) (p g blo : κ → ℝ) (k : κ) : ℝ := if got k then p k - g k else blo k

/-- The upper end (boxlp.rs 1034). -/
def widenHi (got : κ → Bool) (p g bhi : κ → ℝ) (k : κ) : ℝ := if got k then p k + g k else bhi k

/-- **The returned box contains the region** when the outer box does and every solved objective's bound
is valid on it (`certify_hi`, `certify_lo` for the chain, `engineGap_sound` for a fallback). -/
theorem widened_contains {S : (κ → ℝ) → Prop} {blo bhi : κ → ℝ} {gotLo gotHi : κ → Bool}
    {pLo gLo pHi gHi : κ → ℝ} (hS : ∀ z, S z → InBox blo bhi z)
    (hlo : ∀ k, gotLo k = true → ∀ z, S z → pLo k - gLo k ≤ z k)
    (hhi : ∀ k, gotHi k = true → ∀ z, S z → z k ≤ pHi k + gHi k) :
    ∀ z, S z → InBox (widenLo gotLo pLo gLo blo) (widenHi gotHi pHi gHi bhi) z := by
  intro z hz k
  constructor
  · unfold widenLo
    cases h : gotLo k
    · exact (hS z hz k).1
    · exact hlo k h z hz
  · unfold widenHi
    cases h : gotHi k
    · exact (hS z hz k).2
    · exact hhi k h z hz

/-! ### The screen -/

/-- `box_max` (mpqp_utils.rs 551-561): the maximum of `a · x` over the box. -/
noncomputable def boxMax (a lo hi : κ → ℝ) : ℝ :=
  ∑ q, if 0 < a q then a q * hi q else if a q < 0 then a q * lo q else 0

theorem le_boxMax {a lo hi x : κ → ℝ} (h : InBox lo hi x) : a ⬝ᵥ x ≤ boxMax a lo hi := by
  simp only [dotProduct, boxMax]
  refine Finset.sum_le_sum fun q _ => ?_
  obtain ⟨h1, h2⟩ := h q
  split_ifs with hp hn
  · exact mul_le_mul_of_nonneg_left h2 hp.le
  · exact mul_le_mul_of_nonpos_left h1 hn.le
  · have : a q = 0 := le_antisymm (not_lt.mp hp) (not_lt.mp hn)
    rw [this, zero_mul]

/-- **`reject_by` is sound** (mplcp_build.rs 765): a row whose maximum over a box is below
`f - tol`, `tol ≥ 0`, is strictly slack at every point of the box. -/
theorem reject_strict {a lo hi x : κ → ℝ} {f tol : ℝ} (htol : 0 ≤ tol) (h : InBox lo hi x)
    (hrej : boxMax a lo hi < f - tol) : a ⬝ᵥ x < f := by
  have := le_boxMax (a := a) h
  linarith

/-- **Rows strictly slack on a nonempty polyhedron can all be dropped at once.** If every row outside `K`
is strictly slack at every point of `P = {A x ≤ b}`, and `P` has a point, then the rows of `K` alone
describe `P`. (Through `x0 ∈ P` and a point `y` of the `K` rows outside `P`, the segment leaves `P` at a
point where a violated row is tight, so that row is not strictly slack.) -/
theorem drop_slack_rows {A : Matrix m κ ℝ} {b : m → ℝ} (K : Finset m) {x0 : κ → ℝ} (hx0 : InP A b x0)
    (hslack : ∀ j, j ∉ K → ∀ z, InP A b z → (A *ᵥ z) j < b j)
    {y : κ → ℝ} (hy : ∀ j ∈ K, (A *ᵥ y) j ≤ b j) : InP A b y := by
  classical
  by_contra hcon
  simp only [InP, not_forall, not_le] at hcon
  set V := Finset.univ.filter (fun j => b j < (A *ᵥ y) j) with hV
  have hVne : V.Nonempty := by
    obtain ⟨j, hj⟩ := hcon
    exact ⟨j, by simp [hV, hj]⟩
  have hmemV : ∀ {j}, j ∈ V → b j < (A *ᵥ y) j := fun hj => (Finset.mem_filter.mp hj).2
  let t : m → ℝ := fun j => (b j - (A *ᵥ x0) j) / ((A *ᵥ y) j - (A *ᵥ x0) j)
  obtain ⟨j0, hj0V, hmin⟩ := V.exists_min_image t hVne
  have hpos : ∀ j ∈ V, 0 < (A *ᵥ y) j - (A *ᵥ x0) j := fun j hj => by
    have := hmemV hj; linarith [hx0 j]
  have hs0 : 0 ≤ t j0 := div_nonneg (by linarith [hx0 j0]) (hpos j0 hj0V).le
  have hs1 : t j0 ≤ 1 := by
    show (b j0 - (A *ᵥ x0) j0) / ((A *ᵥ y) j0 - (A *ᵥ x0) j0) ≤ 1
    rw [div_le_one₀ (hpos j0 hj0V)]
    linarith [hmemV hj0V]
  set s := t j0 with hs
  set z := x0 + s • (y - x0) with hz
  have hzi : ∀ i, (A *ᵥ z) i = (A *ᵥ x0) i + s * ((A *ᵥ y) i - (A *ᵥ x0) i) := by
    intro i
    simp [hz, mulVec_add, mulVec_smul, mulVec_sub]
  have hzP : InP A b z := by
    intro i
    rw [hzi i]
    by_cases hi : i ∈ V
    · have hle : s ≤ t i := hmin i hi
      have hp := hpos i hi
      have : s * ((A *ᵥ y) i - (A *ᵥ x0) i) ≤ b i - (A *ᵥ x0) i :=
        calc s * ((A *ᵥ y) i - (A *ᵥ x0) i) ≤ t i * ((A *ᵥ y) i - (A *ᵥ x0) i) :=
              mul_le_mul_of_nonneg_right hle hp.le
          _ = b i - (A *ᵥ x0) i := div_mul_cancel₀ _ hp.ne'
      linarith
    · have hyi : (A *ᵥ y) i ≤ b i := by
        simpa [hV] using hi
      have e1 := mul_nonneg (sub_nonneg.mpr hs1) (sub_nonneg.mpr (hx0 i))
      have e2 := mul_nonneg hs0 (sub_nonneg.mpr hyi)
      nlinarith
  have htight : (A *ᵥ z) j0 = b j0 := by
    rw [hzi j0, hs]
    show (A *ᵥ x0) j0 + (b j0 - (A *ᵥ x0) j0) / ((A *ᵥ y) j0 - (A *ᵥ x0) j0) *
      ((A *ᵥ y) j0 - (A *ᵥ x0) j0) = b j0
    rw [div_mul_cancel₀ _ (hpos j0 hj0V).ne']
    ring
  have hj0K : j0 ∉ K := fun hK => by
    have := hy j0 hK
    have := hmemV hj0V
    linarith
  have := hslack j0 hj0K z hzP
  linarith

/-- **The rows the outer box keeps describe the region** (mplcp_build.rs 768-775): when the region has a
point, lies in the outer box, and the dropped rows have `box_max < f - tol` over it, a point of the kept
rows is a point of the region. So the polytope `{el x ≤ fl}` that the chain bounds is the region, and the
outer box contains it: the hypothesis of the author's step 2 holds as stated. -/
theorem live_eq_region {E : Matrix m κ ℝ} {F tol : m → ℝ} (htol : ∀ j, 0 ≤ tol j) {blo bhi : κ → ℝ}
    {x0 : κ → ℝ} (hx0 : InP E F x0) (hB : ∀ z, InP E F z → InBox blo bhi z) (live : Finset m)
    (hlive : ∀ j, j ∉ live → boxMax (E j) blo bhi < F j - tol j)
    {y : κ → ℝ} (hy : ∀ j ∈ live, (E *ᵥ y) j ≤ F j) : InP E F y ∧ InBox blo bhi y := by
  have hP : InP E F y := drop_slack_rows live hx0
    (fun j hj z hz => reject_strict (htol j) (hB z hz) (hlive j hj)) hy
  exact ⟨hP, hB y hP⟩

/-- **The kept rows describe the region.** A row leaves the description of a nonempty polyhedron `P`
in one of two ways: rejected by `reject_by` over a box that contains `P`, or found strictly slack on `P`
(the per-row LP `lp_row_binds`, an LP oracle). Then a point of the kept rows is a point of `P`. Keeping a
row is never unsound; only these rejections need an argument. -/
theorem screen_sound {A : Matrix m κ ℝ} {b tol : m → ℝ} (K : Finset m) (htol : ∀ j, 0 ≤ tol j)
    {x0 : κ → ℝ} (hx0 : InP A b x0)
    (hrej : ∀ j, j ∉ K →
      (∃ lo hi : κ → ℝ, (∀ z, InP A b z → InBox lo hi z) ∧ boxMax (A j) lo hi < b j - tol j) ∨
        (∀ z, InP A b z → (A *ᵥ z) j < b j))
    {y : κ → ℝ} (hy : ∀ j ∈ K, (A *ᵥ y) j ≤ b j) : InP A b y := by
  refine drop_slack_rows K hx0 (fun j hj z hz => ?_) hy
  rcases hrej j hj with ⟨lo, hi, hbox, hb⟩ | h
  · exact reject_strict (htol j) (hbox z hz) hb
  · exact h z hz

/-- **chain-thin's screen keeps every row the region needs** (mplcp_build.rs 741-877 with boxlp.rs
916-1039). The region `P = {E x ≤ F}` has a point and lies in the outer box `[blo, bhi]`. Every objective
the chain solved has a valid bound on `P` (`certify_hi`, `certify_lo`: bit 2 on or off; `engineGap_sound`
for a fallback); one the box cut left out keeps the outer bound. A row not kept was rejected by the outer
box (768-775), by the returned box (842), or by the per-row LP (strictly slack). Then the kept rows describe
`P`. -/
theorem chain_thin_screen {E : Matrix m κ ℝ} {F tol : m → ℝ} (htol : ∀ j, 0 ≤ tol j)
    {x0 : κ → ℝ} (hx0 : InP E F x0) {blo bhi : κ → ℝ} (hB : ∀ z, InP E F z → InBox blo bhi z)
    {gotLo gotHi : κ → Bool} {pLo gLo pHi gHi : κ → ℝ}
    (hlo : ∀ k, gotLo k = true → ∀ z, InP E F z → pLo k - gLo k ≤ z k)
    (hhi : ∀ k, gotHi k = true → ∀ z, InP E F z → z k ≤ pHi k + gHi k)
    (K : Finset m)
    (hK : ∀ j, j ∉ K → boxMax (E j) blo bhi < F j - tol j ∨
      boxMax (E j) (widenLo gotLo pLo gLo blo) (widenHi gotHi pHi gHi bhi) < F j - tol j ∨
      ∀ z, InP E F z → (E *ᵥ z) j < F j)
    (y : κ → ℝ) : (∀ j ∈ K, (E *ᵥ y) j ≤ F j) ↔ InP E F y := by
  refine ⟨fun hy => screen_sound K htol hx0 (fun j hj => ?_) hy, fun hP j _ => hP j⟩
  rcases hK j hj with h | h | h
  · exact Or.inl ⟨blo, bhi, hB, h⟩
  · exact Or.inl ⟨_, _, widened_contains hB hlo hhi, h⟩
  · exact Or.inr h

/-- A row rejected by `reject_by` over a box that contains `P` touches `P` nowhere. -/
theorem reject_not_touch {A : Matrix m κ ℝ} {b : m → ℝ} {lo hi : κ → ℝ} {j : m} {tol : ℝ}
    (htol : 0 ≤ tol) (hbox : ∀ z, InP A b z → InBox lo hi z) (hrej : boxMax (A j) lo hi < b j - tol) :
    ¬ ∃ z, InP A b z ∧ (A *ᵥ z) j = b j := by
  rintro ⟨z, hz, he⟩
  have := reject_strict htol (hbox z hz) hrej
  exact absurd he (ne_of_lt this)

/-- The screen's decision for one live row (mplcp_build.rs 769 and 833-877): rejected by the outer box,
rejected by the returned box, kept when tight at a box point or at the projected centre, else the LP. -/
def screenKeep (rejOuter rejBox tightPt tightProj lp : Bool) : Bool :=
  !rejOuter && !rejBox && (tightPt || tightProj || lp)

/-- **In exact arithmetic the screen keeps exactly the rows that touch the region** (finding 19's
claim, now a theorem): each rejection test implies the row touches nowhere (`reject_not_touch`, with a
box that contains the region), each keep test implies it touches, and the LP decides the rest. So the kept
rows do not depend on which valid boxes are used: bit 2 (a looser box, non-optimal accepted points that
still pass the slack check) changes no kept row in exact arithmetic, it only sends more rows to the LP. -/
theorem screenKeep_iff_touch {rejOuter rejBox tightPt tightProj lp : Bool} {touch : Prop}
    (hO : rejOuter = true → ¬ touch) (hB : rejBox = true → ¬ touch) (hPt : tightPt = true → touch)
    (hPr : tightProj = true → touch) (hLP : lp = true ↔ touch) :
    screenKeep rejOuter rejBox tightPt tightProj lp = true ↔ touch := by
  unfold screenKeep
  cases rejOuter <;> cases rejBox <;> cases tightPt <;> cases tightProj <;> cases lp <;>
    simp_all

/-! ### Bit 1: the completed start -/

/-- The check of bit 1 (boxlp.rs 583-598, at 592): every slack at the vertex of the completed basis is at least
`-1e-8 (1 + |b_j|)`. -/
def startOK (A : Matrix m κ ℝ) (b : m → ℝ) (x : κ → ℝ) : Prop :=
  ∀ j, -(1e-8 * (1 + |b j|)) ≤ b j - (A *ᵥ x) j

/-- **Bit 1's start is feasible within the margin**: a completed start passes only when every row holds
up to `1e-8 (1 + |b_j|)`. No bound depends on the start: `certGap_sound` holds for any point. -/
theorem start_check_feasible {A : Matrix m κ ℝ} {b : m → ℝ} {x : κ → ℝ} (h : startOK A b x) :
    ∀ j, (A *ᵥ x) j ≤ b j + 1e-8 * (1 + |b j|) := fun j => by
  have := h j
  linarith

end ChainThin

end Rpopt
