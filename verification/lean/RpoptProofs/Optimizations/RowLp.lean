/-
Round 36, item 2: P1, smaller per-row LPs (merged at 6cd9b982; `MPLCP_ROWLP` bit 0, the default with
the gate `MPLCP_ROWLP_MIN = 40`). In `lp_path` (mplcp_build.rs 1140) every row test that reaches the
LP (`test`, 1320-1426) used to call `lp_row_binds` on all live rows. With bit 0 it gets the live rows
minus the rows the chain's box rejects (removed at the build's first row LP, 1411-1420) and minus the
rows an earlier decided "does not bind" of the same build removed (`row_lp_verdict`, 1012-1063, removal
at 1058-1060). Undecided rows stay.

* (a) `drop_tight_nowhere`, `binds_reduced_iff`: rows tight nowhere on a nonempty `P` can be dropped,
  and each row LP's question is a property of `P`; `run_exact`, `p1_exact`: in exact arithmetic P1's
  verdicts are main's, for every order of the tests. `empty_breaks`: `P ≠ ∅` is needed.
* (b) `cert_mono`, `cert_slack`, `acceptBound_pad`, `reduced_ray_full`: a Farkas certificate found on
  a subset of the rows (the reduced LP's accepted ray, padded with zeros) certifies the full system with
  the same bound, so every reduced "does not bind" is sound on the full rows; `fp_removed_slack`,
  `fp_poly_eq`: with any LP answers, every row P1 removes is tight nowhere on `P` and every reduced
  polytope is `P`. `cert_excludes_point`: a reduced "does not bind" never meets a full LP point;
  `wedge_disagree`: the other direction (a reduced "binds" where main's LP proves "does not bind") is
  possible, and only keeps a row.
* (c) `tight_twin`, `binds_twin`, `twins_together`: duplicate or proportional rows bind together, so
  they are removed together or kept together; with (a) the order of the tests does not matter.
* (d) `chain_reject_slack`, `init_slack`: the box-chain rejections are `reject_by` with the chain's
  returned box, the predicate main's `test` uses (1329), and reject only rows tight nowhere on `P`.
* The gate: `gate_off`, `gate_eq`, `run_nil_removed`.
-/
import RpoptProofs.Optimizations.ChainThin
import RpoptProofs.Foundations.FarkasAccept

open Matrix

set_option linter.unusedSectionVars false

namespace Rpopt

namespace RowLp

open ChainThin

variable {m κ : Type*} [Fintype m] [Fintype κ] [DecidableEq m] [DecidableEq κ]

/-! ### (a) Rows tight nowhere, and the exact model -/

/-- The polytope of the rows `S` (`el`, `fl` restricted to `S`). -/
def InPS (A : Matrix m κ ℝ) (b : m → ℝ) (S : Finset m) (z : κ → ℝ) : Prop :=
  ∀ j ∈ S, (A *ᵥ z) j ≤ b j

/-- The question of `lp_row_binds` (lp.rs 112-126) on the rows `S`: is `{z ∈ P_S : a_q z = b_q}`
nonempty? (`lp_feasible_from` with row `q` at equality.) -/
def Binds (A : Matrix m κ ℝ) (b : m → ℝ) (S : Finset m) (q : m) : Prop :=
  ∃ z, InPS A b S z ∧ (A *ᵥ z) q = b q

/-- Row `j` is tight nowhere on `P = {A z ≤ b}`. -/
def Slack (A : Matrix m κ ℝ) (b : m → ℝ) (j : m) : Prop := ∀ z, InP A b z → (A *ᵥ z) j < b j

theorem inPS_univ {A : Matrix m κ ℝ} {b : m → ℝ} {z : κ → ℝ} :
    InPS A b Finset.univ z ↔ InP A b z :=
  ⟨fun h j => h j (Finset.mem_univ j), fun h j _ => h j⟩

/-- **(a) Removing rows that are tight nowhere leaves `P` unchanged** (the doc comment of `RowSet`,
mplcp_build.rs 862-869). `P` must have a point (the Chebyshev centre of the build). -/
theorem drop_tight_nowhere {A : Matrix m κ ℝ} {b : m → ℝ} (R : Finset m) {x0 : κ → ℝ}
    (hx0 : InP A b x0) (hR : ∀ j ∈ R, Slack A b j) (y : κ → ℝ) :
    InPS A b (Finset.univ \ R) y ↔ InP A b y := by
  refine ⟨fun hy => drop_slack_rows (Finset.univ \ R) hx0 (fun j hj z hz => ?_) hy,
    fun h j _ => h j⟩
  exact hR j (by simpa using hj) z hz

/-- A row LP's question depends only on the polytope of its rows. -/
theorem binds_congr {A : Matrix m κ ℝ} {b : m → ℝ} {S T : Finset m} (q : m)
    (h : ∀ z, InPS A b S z ↔ InPS A b T z) : Binds A b S q ↔ Binds A b T q :=
  ⟨fun ⟨z, hz, he⟩ => ⟨z, (h z).mp hz, he⟩, fun ⟨z, hz, he⟩ => ⟨z, (h z).mpr hz, he⟩⟩

/-- **So every verdict is the same on the reduced rows** (exact arithmetic). -/
theorem binds_reduced_iff {A : Matrix m κ ℝ} {b : m → ℝ} (R : Finset m) {x0 : κ → ℝ}
    (hx0 : InP A b x0) (hR : ∀ j ∈ R, Slack A b j) (q : m) :
    Binds A b (Finset.univ \ R) q ↔ Binds A b Finset.univ q :=
  binds_congr q fun z => (drop_tight_nowhere R hx0 hR z).trans inPS_univ.symm

/-- A "does not bind" on `P` means the row is tight nowhere. -/
theorem not_binds_slack {A : Matrix m κ ℝ} {b : m → ℝ} {q : m} (h : ¬ Binds A b Finset.univ q) :
    Slack A b q := fun z hz =>
  lt_of_le_of_ne (hz q) fun he => h ⟨z, inPS_univ.mpr hz, he⟩

/-- The run of `row_lp_verdict` over the build's row tests (any order, rows in `qs`), with the
verdict `V S q` of the row LP on the rows `S` (`true`: binds). Starting from the removed set `R`, a row
whose verdict is "does not bind" is removed before the next test. -/
def run (V : Finset m → m → Bool) : List m → Finset m → List Bool
  | [], _ => []
  | q :: qs, R =>
      V (Finset.univ \ R) q :: run V qs (if V (Finset.univ \ R) q then R else insert q R)

/-- **P1 gives main's verdicts** for any verdict function that (1) depends only on the polytope of its
rows and (2) says "does not bind" only of rows tight nowhere on `P`, whatever the order of the tests
and whenever the rows removed at the start are tight nowhere (the box-chain rejections, (d)). -/
theorem run_exact {A : Matrix m κ ℝ} {b : m → ℝ} (V : Finset m → m → Bool) {x0 : κ → ℝ}
    (hx0 : InP A b x0)
    (hV : ∀ S q, (∀ z, InPS A b S z ↔ InP A b z) → V S q = V Finset.univ q)
    (hF : ∀ q, V Finset.univ q = false → Slack A b q) :
    ∀ (qs : List m) (R : Finset m), (∀ j ∈ R, Slack A b j) →
      run V qs R = qs.map (V Finset.univ) := by
  intro qs
  induction qs with
  | nil => intro R _; rfl
  | cons q qs ih =>
    intro R hR
    have hq : V (Finset.univ \ R) q = V Finset.univ q := hV _ q (drop_tight_nowhere R hx0 hR)
    simp only [run, List.map_cons, hq]
    congr 1
    apply ih
    cases hv : V Finset.univ q
    · intro j hj
      rcases Finset.mem_insert.mp (by simpa [hv] using hj) with rfl | hj'
      · exact hF j hv
      · exact hR j hj'
    · simpa [hv] using hR

open Classical in
/-- **(a) The exact model:** the LP is an oracle (`decide (Binds ...)`), and `P` has a point. Then P1's
verdicts are main's, for every order of the tests. -/
theorem p1_exact {A : Matrix m κ ℝ} {b : m → ℝ} {x0 : κ → ℝ} (hx0 : InP A b x0)
    (qs : List m) (R : Finset m) (hR : ∀ j ∈ R, Slack A b j) :
    run (fun S q => decide (Binds A b S q)) qs R =
      qs.map (fun q => decide (Binds A b Finset.univ q)) := by
  refine run_exact _ hx0 (fun S q hS => ?_) (fun q hq => ?_) qs R hR
  · exact decide_eq_decide.mpr (binds_congr q fun z => (hS z).trans inPS_univ.symm)
  · exact not_binds_slack (of_decide_eq_false hq)

/-- The rows `x ≤ 0` and `-x ≤ -1` of the empty polytope (one parameter). -/
noncomputable def eA : Matrix (Fin 2) (Fin 1) ℝ := !![1; -1]
noncomputable def eB : Fin 2 → ℝ := ![0, -1]

/-- **`P ≠ ∅` is needed.** On the empty polytope every row is tight nowhere; removing row 1 makes row
0 bind (at `x = 0`), where on all rows it does not. (`lp_path` runs only after the Chebyshev LP found a
centre, so its live polytope has a point.) -/
theorem empty_breaks :
    Slack eA eB 1 ∧ Binds eA eB {0} 0 ∧ ¬ Binds eA eB Finset.univ 0 := by
  have hrow : ∀ z : Fin 1 → ℝ, (eA *ᵥ z) 0 = z 0 ∧ (eA *ᵥ z) 1 = -z 0 := by
    intro z; constructor <;> simp [eA, mulVec, dotProduct]
  refine ⟨fun z hz => ?_, ⟨fun _ => 0, fun j hj => ?_, ?_⟩, ?_⟩
  · have h0 := hz 0; have h1 := hz 1
    rw [(hrow z).1] at h0; rw [(hrow z).2] at h1
    simp [eB] at h0 h1
    linarith
  · rw [Finset.mem_singleton] at hj; subst hj
    rw [(hrow _).1]; simp [eB]
  · rw [(hrow _).1]; simp [eB]
  · rintro ⟨z, hz, he⟩
    have h1 := hz 1 (Finset.mem_univ _)
    rw [(hrow z).1] at he; rw [(hrow z).2] at h1
    simp [eB] at he h1
    linarith

/-! ### (b) Certificates found on a subset of the rows -/

/-- What an accepted Farkas ray of the row LP on the rows `S` proves (finding 39, `row_test_sound`):
no point of the box satisfies the rows of `S` within the band `t` and row `q` within `t` of equality. -/
def Cert (A : Matrix m κ ℝ) (b : m → ℝ) (inBox : (κ → ℝ) → Prop) (t : m → ℝ) (S : Finset m)
    (q : m) : Prop :=
  ¬ ∃ z, inBox z ∧ (∀ j ∈ S, (A *ᵥ z) j ≤ b j + t j) ∧ |(A *ᵥ z) q - b q| ≤ t q

/-- **(b) A certificate on fewer rows is a certificate on more.** -/
theorem cert_mono {A : Matrix m κ ℝ} {b : m → ℝ} {inBox : (κ → ℝ) → Prop} {t : m → ℝ}
    {S T : Finset m} {q : m} (hST : S ⊆ T) (h : Cert A b inBox t S q) : Cert A b inBox t T q :=
  fun ⟨z, hz, hT, hq⟩ => h ⟨z, hz, fun j hj => hT j (hST hj), hq⟩

/-- **A reduced "does not bind" is sound on the full rows:** with `P` inside the box (the declared
`row_box`, the outer box `blo`, `bhi` of `lp_path`, 1159), the row is tight nowhere on `P`, by more than
its band. No premise of (a) is used: the reduced polytope may be anything. -/
theorem cert_slack {A : Matrix m κ ℝ} {b : m → ℝ} {inBox : (κ → ℝ) → Prop} {t : m → ℝ}
    {S : Finset m} {q : m} (h : Cert A b inBox t S q) (hB : ∀ z, InP A b z → inBox z)
    (ht : ∀ j, 0 ≤ t j) : ∀ z, InP A b z → (A *ᵥ z) q < b q - t q := by
  intro z hz
  by_contra hcon
  push Not at hcon
  refine h ⟨z, hB z hz, fun j _ => by linarith [hz j, ht j], ?_⟩
  rw [abs_le]; constructor <;> linarith [hz q]

/-- A ray of the reduced LP, padded with zeros on the removed rows. -/
noncomputable def pad (S : Finset m) (y : S → ℝ) : m → ℝ :=
  fun i => if h : i ∈ S then y ⟨i, h⟩ else 0

theorem sum_pad (S : Finset m) (y : S → ℝ) (f : m → ℝ) :
    ∑ i : S, y i * f i = ∑ i, pad S y i * f i := by
  have h1 : ∑ i, pad S y i * f i = ∑ i ∈ S, pad S y i * f i := by
    refine (Finset.sum_subset (Finset.subset_univ S) fun i _ hi => ?_).symm
    simp [pad, hi]
  rw [h1, ← Finset.sum_coe_sort S]
  refine Finset.sum_congr rfl fun i _ => ?_
  simp [pad, i.2]

theorem abs_pad (S : Finset m) (y : S → ℝ) (i : m) : |pad S y i| = pad S (fun j => |y j|) i := by
  unfold pad; split_ifs <;> simp

/-- **The padded ray has the same bound on the full system** (`acceptBound` of finding 39, in exact
arithmetic): the zeros add nothing to `b · y`, to `Aᵀ y` or to the band term. -/
theorem acceptBound_pad (A : Matrix m κ ℝ) (b : m → ℝ) (S : Finset m) (R : κ → ℝ) (t : m → ℝ)
    (y : S → ℝ) :
    acceptBound (A.submatrix (Subtype.val : S → m) id) (fun i : S => b i) R (fun i : S => t i) y =
      acceptBound A b R t (pad S y) := by
  unfold acceptBound
  have hvec : y ᵥ* A.submatrix (Subtype.val : S → m) id = pad S y ᵥ* A := by
    ext k
    simp only [vecMul, dotProduct, submatrix_apply, id]
    exact sum_pad S y (fun i => A i k)
  rw [hvec]
  congr 1
  · congr 1
    simp only [dotProduct]
    exact sum_pad S y b
  · have : ∑ i : S, |y i| * t i = ∑ i, pad S (fun j => |y j|) i * t i := sum_pad S _ t
    rw [this]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [abs_pad]

/-- **(b) The reduced LP's ray certifies the full system.** The reduced row LP has the rows `S` (with
`q ∈ S` at equality); its accepted ray `y` (nonnegative on the inequality rows) padded with zeros is an
accepted ray of the full row LP, so no point of the box satisfies all live rows within `t` and row `q`
within `t` of equality (`farkas_accept_sound`). -/
theorem reduced_ray_full (A : Matrix m κ ℝ) (b : m → ℝ) (S : Finset m) (q : m) (y : S → ℝ)
    (hy : ∀ i : S, (i : m) ≠ q → 0 ≤ y i) (R : κ → ℝ) (t : m → ℝ) {extra : ℝ} (hextra : 0 ≤ extra)
    (hacc : acceptBound (A.submatrix (Subtype.val : S → m) id) (fun i : S => b i) R
      (fun i : S => t i) y + extra < 0) :
    ¬ ∃ z : κ → ℝ, (∀ k, |z k| ≤ R k) ∧ (∀ i, i ≠ q → (A *ᵥ z) i ≤ b i + t i) ∧
      |(A *ᵥ z) q - b q| ≤ t q := by
  rw [acceptBound_pad] at hacc
  have hpad : ∀ i, ¬ (i = q) → 0 ≤ pad S y i := by
    intro i hi
    unfold pad
    split_ifs with h
    · exact hy ⟨i, h⟩ hi
    · exact le_rfl
  rintro ⟨z, hz, hI, hE⟩
  exact farkas_accept_sound A b (fun i => i = q) (pad S y) hpad R t hextra hacc
    ⟨z, hz, hI, fun i hi => by rw [hi]; exact hE⟩

/-- **A reduced "does not bind" never meets a full LP point** inside the box: with the primal
tolerance `τ` at most the band `t` (lp-cert2's design), main's LP cannot have found a point of the full
rows with row `q` tight where P1's reduced LP proved there is none. -/
theorem cert_excludes_point {A : Matrix m κ ℝ} {b : m → ℝ} {inBox : (κ → ℝ) → Prop} {t τ : m → ℝ}
    {S T : Finset m} {q : m} (hST : S ⊆ T) (h : Cert A b inBox t S q) (hτ : ∀ j, τ j ≤ t j)
    {x : κ → ℝ} (hx : inBox x) (hT : ∀ j ∈ T, (A *ᵥ x) j ≤ b j + τ j)
    (hq : |(A *ᵥ x) q - b q| ≤ τ q) : False :=
  cert_mono hST h ⟨x, hx, fun j hj => le_trans (hT j hj) (by linarith [hτ j]), le_trans hq (hτ q)⟩

/-- The wedge `0 ≤ y ≤ x / 1000`, `x ≤ 1` (rows 0 to 2), the removed row `-x ≤ 1` (row 3) and the
tested row `-x ≤ 2` (row 4), with `z = (x, y)`. -/
noncomputable def wA : Matrix (Fin 5) (Fin 2) ℝ := !![0, -1; -(1 / 1000), 1; 1, 0; -1, 0; -1, 0]
noncomputable def wB : Fin 5 → ℝ := ![0, 0, 1, 1, 2]

theorem wA_apply (z : Fin 2 → ℝ) :
    (wA *ᵥ z) 0 = -z 1 ∧ (wA *ᵥ z) 1 = -(1 / 1000) * z 0 + z 1 ∧ (wA *ᵥ z) 2 = z 0 ∧
      (wA *ᵥ z) 3 = -z 0 ∧ (wA *ᵥ z) 4 = -z 0 := by
  refine ⟨?_, ?_, ?_, ?_, ?_⟩ <;> simp [wA, mulVec, dotProduct, Fin.sum_univ_two]

/-- **The other direction can happen, and only keeps a row.** On the wedge, rows 3 and 4 are tight
nowhere on `P` (which has the point `(1/2, 0)`). P1 has removed row 3; its reduced LP for row 4 finds a
point within the band `τ = 1e-3` (`(-2, -1e-3)`: the band of the thin wedge reaches `x = -2`), so P1
keeps row 4. Main's LP on all rows has no such point for any band below `1/2` (row 3 forbids it), so it
removes row 4. Both are correct about `P`: row 4 is redundant, and keeping it costs one empty facet
search. -/
theorem wedge_disagree :
    InP wA wB ![1 / 2, 0] ∧ Slack wA wB 3 ∧ Slack wA wB 4 ∧
      (∀ j ∈ (Finset.univ \ {3} : Finset (Fin 5)),
        (wA *ᵥ ![-2, -(1 / 1000)]) j ≤ wB j + 1 / 1000) ∧
      |(wA *ᵥ ![-2, -(1 / 1000)]) 4 - wB 4| ≤ 1 / 1000 ∧
      Cert wA wB (fun _ => True) (fun _ => 1 / 1000) Finset.univ 4 := by
  have hslack : ∀ z, InP wA wB z → 0 ≤ z 0 := by
    intro z hz
    obtain ⟨h0, h1, _, _, _⟩ := wA_apply z
    have a := hz 0; have c := hz 1
    rw [h0] at a; rw [h1] at c
    simp [wB] at a c
    linarith
  refine ⟨fun j => ?_, fun z hz => ?_, fun z hz => ?_, fun j hj => ?_, ?_, ?_⟩
  · obtain ⟨h0, h1, h2, h3, h4⟩ := wA_apply ![1 / 2, 0]
    fin_cases j
    · show (wA *ᵥ ![1 / 2, 0]) 0 ≤ wB 0; rw [h0]; norm_num [wB]
    · show (wA *ᵥ ![1 / 2, 0]) 1 ≤ wB 1; rw [h1]; norm_num [wB]
    · show (wA *ᵥ ![1 / 2, 0]) 2 ≤ wB 2; rw [h2]; norm_num [wB]
    · show (wA *ᵥ ![1 / 2, 0]) 3 ≤ wB 3; rw [h3]; norm_num [wB]
    · show (wA *ᵥ ![1 / 2, 0]) 4 ≤ wB 4; rw [h4]; norm_num [wB]
  · obtain ⟨_, _, _, h3, _⟩ := wA_apply z
    have := hslack z hz
    rw [h3]; norm_num [wB]; linarith
  · obtain ⟨_, _, _, _, h4⟩ := wA_apply z
    have := hslack z hz
    rw [h4]; norm_num [wB]; linarith
  · obtain ⟨h0, h1, h2, h3, h4⟩ := wA_apply ![-2, -(1 / 1000)]
    fin_cases j
    · show (wA *ᵥ ![-2, -(1 / 1000)]) 0 ≤ wB 0 + 1 / 1000; rw [h0]; norm_num [wB]
    · show (wA *ᵥ ![-2, -(1 / 1000)]) 1 ≤ wB 1 + 1 / 1000; rw [h1]; norm_num [wB]
    · show (wA *ᵥ ![-2, -(1 / 1000)]) 2 ≤ wB 2 + 1 / 1000; rw [h2]; norm_num [wB]
    · simp at hj
    · show (wA *ᵥ ![-2, -(1 / 1000)]) 4 ≤ wB 4 + 1 / 1000; rw [h4]; norm_num [wB]
  · obtain ⟨_, _, _, _, h4⟩ := wA_apply ![-2, -(1 / 1000)]
    rw [h4]; norm_num [wB]
  · rintro ⟨z, _, hT, hq⟩
    obtain ⟨_, _, _, h3, h4⟩ := wA_apply z
    have a := hT 3 (Finset.mem_univ _)
    rw [h3] at a; rw [h4] at hq
    norm_num [wB] at a hq
    rw [abs_le] at hq
    linarith [hq.1]

/-- The removal of `row_lp_verdict` (1058-1060): only after a decided "does not bind". -/
inductive Verd
  | binds
  | notBinds
  | undecided
  deriving DecidableEq

/-- The removed set after the tests `qs`, from `R`, with any LP answers `W S q` on the rows `S`. -/
def finalR (W : Finset m → m → Verd) : List m → Finset m → Finset m
  | [], R => R
  | q :: qs, R => finalR W qs (if W (Finset.univ \ R) q = .notBinds then insert q R else R)

/-- **With any LP answers, P1 removes only rows tight nowhere on `P`:** every decided "does not bind"
is a certificate on its rows (finding 39), `P` lies in the box, and the rows removed at the start are
tight nowhere ((d)). Undecided and "binds" answers remove nothing. -/
theorem fp_removed_slack {A : Matrix m κ ℝ} {b : m → ℝ} {inBox : (κ → ℝ) → Prop} {t : m → ℝ}
    (W : Finset m → m → Verd) (hW : ∀ S q, W S q = .notBinds → Cert A b inBox t S q)
    (hB : ∀ z, InP A b z → inBox z) (ht : ∀ j, 0 ≤ t j) :
    ∀ (qs : List m) (R : Finset m), (∀ j ∈ R, Slack A b j) → ∀ j ∈ finalR W qs R, Slack A b j := by
  intro qs
  induction qs with
  | nil => intro R hR; exact hR
  | cons q qs ih =>
    intro R hR
    apply ih
    by_cases hw : W (Finset.univ \ R) q = .notBinds
    · rw [if_pos hw]
      intro j hj
      rcases Finset.mem_insert.mp hj with rfl | hj'
      · intro z hz
        have := cert_slack (hW _ _ hw) hB ht z hz
        linarith [ht j]
      · exact hR j hj'
    · rw [if_neg hw]; exact hR

/-- **Every reduced polytope is `P`** at every stage of the build, whatever the LP answered, when `P`
has a point. So P1's question is main's question at every test; only the LP's arithmetic on a smaller
input differs (another pivot path), which can move a verdict inside the tolerance band. -/
theorem fp_poly_eq {A : Matrix m κ ℝ} {b : m → ℝ} {inBox : (κ → ℝ) → Prop} {t : m → ℝ}
    (W : Finset m → m → Verd) (hW : ∀ S q, W S q = .notBinds → Cert A b inBox t S q)
    (hB : ∀ z, InP A b z → inBox z) (ht : ∀ j, 0 ≤ t j) {x0 : κ → ℝ} (hx0 : InP A b x0)
    (qs : List m) (R : Finset m) (hR : ∀ j ∈ R, Slack A b j) (y : κ → ℝ) :
    InPS A b (Finset.univ \ finalR W qs R) y ↔ InP A b y :=
  drop_tight_nowhere _ hx0 (fp_removed_slack W hW hB ht qs R hR) y

/-! ### (c) Duplicate and proportional rows -/

/-- Rows `q` and `q'` with `a_q' = c a_q`, `b_q' = c b_q`, `c ≠ 0` (a duplicate is `c = 1`) are tight
at the same points. -/
theorem tight_twin {A : Matrix m κ ℝ} {b : m → ℝ} {q q' : m} {c : ℝ} (hc : c ≠ 0)
    (hA : A q' = c • A q) (hb : b q' = c * b q) (z : κ → ℝ) :
    (A *ᵥ z) q' = b q' ↔ (A *ᵥ z) q = b q := by
  have : (A *ᵥ z) q' = c * (A *ᵥ z) q := by
    simp only [mulVec, hA, smul_dotProduct, smul_eq_mul]
  rw [this, hb]
  constructor
  · intro h; exact mul_left_cancel₀ hc h
  · intro h; rw [h]

/-- **(c) Twins bind together** on any row set. -/
theorem binds_twin {A : Matrix m κ ℝ} {b : m → ℝ} {q q' : m} {c : ℝ} (hc : c ≠ 0)
    (hA : A q' = c • A q) (hb : b q' = c * b q) (S : Finset m) :
    Binds A b S q ↔ Binds A b S q' :=
  ⟨fun ⟨z, hz, he⟩ => ⟨z, hz, (tight_twin hc hA hb z).mpr he⟩,
    fun ⟨z, hz, he⟩ => ⟨z, hz, (tight_twin hc hA hb z).mp he⟩⟩

open Classical in
/-- **So they are removed together or kept together** in the exact model: both verdicts are main's
(`p1_exact`), and main's are equal. The order of the tests changes neither. -/
theorem twins_together {A : Matrix m κ ℝ} {b : m → ℝ} {q q' : m} {c : ℝ} (hc : c ≠ 0)
    (hA : A q' = c • A q) (hb : b q' = c * b q) :
    decide (Binds A b Finset.univ q) = decide (Binds A b Finset.univ q') := by
  exact decide_eq_decide.mpr (binds_twin hc hA hb _)

/-! ### (d) The box-chain rejections -/

/-- **(d) A row the chain's box rejects is tight nowhere on `P`.** The rejection is `reject_by` (1164)
over the box `box_chain_cut` returned (boxlp.rs 1052-1055), as in main's `test` (1329); it contains `P` when
the outer box does (`hB`, the propagated `theta_bbox`) and every solved objective's bound is valid
(`certify_hi`, `certify_lo`, `engineGap_sound`; finding 59 for rounding). No Farkas box enters here;
finding 39's box assumption is `hB` again, for the row LPs of (b). -/
theorem chain_reject_slack {A : Matrix m κ ℝ} {b tol : m → ℝ} {j : m} (htol : 0 ≤ tol j)
    {blo bhi : κ → ℝ} (hB : ∀ z, InP A b z → InBox blo bhi z)
    {gotLo gotHi : κ → Bool} {pLo gLo pHi gHi : κ → ℝ}
    (hlo : ∀ k, gotLo k = true → ∀ z, InP A b z → pLo k - gLo k ≤ z k)
    (hhi : ∀ k, gotHi k = true → ∀ z, InP A b z → z k ≤ pHi k + gHi k)
    (hrej : boxMax (A j) (widenLo gotLo pLo gLo blo) (widenHi gotHi pHi gHi bhi) < b j - tol j) :
    Slack A b j := fun z hz =>
  reject_strict htol (widened_contains hB hlo hhi z hz) hrej

/-- **The removed set P1 starts from** (1411-1420: every live row the chain's box rejects) consists of
rows tight nowhere on `P`, so `run_exact`, `p1_exact`, `fp_removed_slack` and `fp_poly_eq` apply. -/
theorem init_slack {A : Matrix m κ ℝ} {b tol : m → ℝ} (htol : ∀ j, 0 ≤ tol j)
    {blo bhi : κ → ℝ} (hB : ∀ z, InP A b z → InBox blo bhi z)
    {gotLo gotHi : κ → Bool} {pLo gLo pHi gHi : κ → ℝ}
    (hlo : ∀ k, gotLo k = true → ∀ z, InP A b z → pLo k - gLo k ≤ z k)
    (hhi : ∀ k, gotHi k = true → ∀ z, InP A b z → z k ≤ pHi k + gHi k) :
    ∀ j ∈ Finset.univ.filter (fun j =>
        boxMax (A j) (widenLo gotLo pLo gLo blo) (widenHi gotHi pHi gHi bhi) < b j - tol j),
      Slack A b j := by
  intro j hj
  exact chain_reject_slack (htol j) hB hlo hhi (Finset.mem_filter.mp hj).2

/-! ### The gate -/

/-- The verdicts of one build: the original path when the gate is off (`el.rows < MPLCP_ROWLP_MIN`,
1406-1410: `rs.off`, and `lp_row_binds` on all live rows is called directly, 1424), else P1's run. -/
def p1Verdicts (off : Bool) (V : Finset m → m → Bool) (qs : List m) (R0 : Finset m) : List Bool :=
  if off then qs.map (V Finset.univ) else run V qs R0

/-- **The gate is the original path.** -/
theorem gate_off (V : Finset m → m → Bool) (qs : List m) (R0 : Finset m) :
    p1Verdicts true V qs R0 = qs.map (V Finset.univ) := rfl

open Classical in
/-- **Both procedures give main's verdicts** in the exact model, so the gate only chooses between them. -/
theorem gate_eq {A : Matrix m κ ℝ} {b : m → ℝ} {x0 : κ → ℝ} (hx0 : InP A b x0) (off : Bool)
    (qs : List m) (R0 : Finset m) (hR : ∀ j ∈ R0, Slack A b j) :
    p1Verdicts off (fun S q => decide (Binds A b S q)) qs R0 =
      qs.map (fun q => decide (Binds A b Finset.univ q)) := by
  cases off
  · exact p1_exact hx0 qs R0 hR
  · rfl

/-- With nothing removed yet (`rs.nrem == 0`, 1023) the LP runs on all live rows. -/
theorem run_nil_removed (V : Finset m → m → Bool) (q : m) (qs : List m) :
    (run V (q :: qs) ∅).head? = some (V Finset.univ q) := by
  simp [run]

end RowLp

end Rpopt
