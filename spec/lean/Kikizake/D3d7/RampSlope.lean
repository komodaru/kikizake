import Std.Tactic
import Kikizake.Float

/-! The x87 division used by the software Ramp rasterizer. For positive
binary32 inputs in [1, 2), the normal result of the binary64 division is
chopped to binary32. Numerator and denominator below are the integer
significands, including their leading one. -/
namespace Kikizake.D3d7.RampSlope

/-- An integer increment below the finer-grid scale cannot carry a rounded
finer-grid quotient into the next coarser-grid unit. -/
private theorem roundedFineThenChopped
    (numerator denominator scale increment : Nat)
    (positive : 0 < denominator)
    (room : increment < scale) :
    ((numerator * scale + increment) / denominator) / scale =
      numerator / denominator := by
  rw [Nat.div_div_eq_div_mul]
  have rest : numerator % denominator * scale + increment < denominator * scale := by
    calc
      _ < numerator % denominator * scale + scale := Nat.add_lt_add_left room _
      _ = (numerator % denominator + 1) * scale := by simp [Nat.add_mul]
      _ ≤ _ := Nat.mul_le_mul_right _ (Nat.mod_lt _ positive)
  have split :
      numerator * scale + increment =
        numerator % denominator * scale + increment
          + (denominator * scale) * (numerator / denominator) := by
    calc
      _ = (numerator % denominator + denominator * (numerator / denominator)) * scale + increment :=
        congrArg (fun n => n * scale + increment) (Nat.mod_add_div numerator denominator).symm
      _ = _ := by
        simp only [Nat.add_mul]
        ac_rfl
  rw [split, Nat.add_mul_div_left _ _ (Nat.mul_pos positive (by omega))]
  rw [Nat.div_eq_of_lt rest, Nat.zero_add]

/-- At a normalized f32 ratio, the integer increment for round-to-nearest
binary64 cannot change the 24-bit result obtained by chopping it. The common
normalized exponent is a premise of the encoding into these integer units. -/
private theorem normalizedF64RoundDoesNotCarryIntoF32Chop
    (numerator denominator increment : Nat) (positive : 0 < denominator)
    (maxSignificand : denominator < 16777216)
    (rounding : increment ≤ denominator / 2) :
    ((numerator * 536870912 + increment) / denominator) / 536870912 =
      numerator / denominator :=
  roundedFineThenChopped _ _ _ _ positive (by omega)

/-- The exact product after chopping a quotient lies below its numerator,
within one divisor in the same integer units. -/
private theorem choppedQuotientProductInterval
    (numerator denominator : Nat) (positive : 0 < denominator) :
    denominator * (numerator / denominator) ≤ numerator ∧
      numerator < denominator * (numerator / denominator) + denominator := by
  have parts := Nat.mod_add_div numerator denominator
  have rem := Nat.mod_lt numerator positive
  omega

/-- The significand rounding decision from `Kikizake.Kikizake.Float.round`, with
the exponent and scale already fixed. -/
private def gridRoundEven (numerator denominator : Nat) : Nat :=
  let integer := numerator / denominator
  let remainder := numerator % denominator
  if 2 * remainder > denominator ∨ (2 * remainder = denominator ∧ integer % 2 = 1)
  then integer + 1 else integer

private theorem normalizedF64NearestEvenThenF32Chop
    (numerator denominator : Nat) (positive : 0 < denominator)
    (maxSignificand : denominator < 16777216) :
    gridRoundEven (numerator * 536870912) denominator / 536870912 =
      numerator / denominator := by
  have floorBound (n : Nat) : n / denominator ≤ gridRoundEven n denominator := by
    unfold gridRoundEven
    dsimp
    split <;> omega
  have ceilBound (n : Nat) : gridRoundEven n denominator ≤ (n + denominator / 2) / denominator := by
    unfold gridRoundEven
    dsimp
    split
    · apply (Nat.le_div_iff_mul_le positive).2
      rw [Nat.add_mul, Nat.one_mul, Nat.mul_comm (n / denominator) denominator]
      have parts := Nat.mod_add_div n denominator
      omega
    · exact Nat.div_le_div_right (Nat.le_add_right _ _)
  apply Nat.le_antisymm
  · calc
      _ ≤ ((numerator * 536870912 + denominator / 2) / denominator) / 536870912 :=
        Nat.div_le_div_right (ceilBound _)
      _ = _ := normalizedF64RoundDoesNotCarryIntoF32Chop _ _ _ positive maxSignificand (Nat.le_refl _)
  · calc
      _ = ((numerator * 536870912 + 0) / denominator) / 536870912 :=
        (normalizedF64RoundDoesNotCarryIntoF32Chop _ _ _ positive maxSignificand (Nat.zero_le _)).symm
      _ ≤ _ := Nat.div_le_div_right (by simpa using floorBound (numerator * 536870912))

/-- Put the ratio of two binary32 normal significands on the integer grid
for a 24-bit quotient. The exponent correction is zero or minus one. -/
private def coarseRatioNumerator (numerator denominator : Nat) : Nat :=
  numerator * (if denominator ≤ numerator then 8388608 else 16777216)

private theorem coarseRatioSignificandRange
    (numerator denominator : Nat)
    (numeratorNormal : 8388608 ≤ numerator ∧ numerator < 16777216)
    (denominatorNormal : 8388608 ≤ denominator ∧ denominator < 16777216) :
    8388608 ≤ coarseRatioNumerator numerator denominator / denominator ∧
      coarseRatioNumerator numerator denominator / denominator < 16777216 := by
  have positive : 0 < denominator := by omega
  unfold coarseRatioNumerator
  split
  all_goals
    constructor
    · apply (Nat.le_div_iff_mul_le positive).2
      omega
    · apply (Nat.div_lt_iff_lt_mul positive).2
      omega

private theorem fineRatioSignificandRange
    (numerator denominator : Nat)
    (numeratorNormal : 8388608 ≤ numerator ∧ numerator < 16777216)
    (denominatorNormal : 8388608 ≤ denominator ∧ denominator < 16777216) :
    let rounded := gridRoundEven (coarseRatioNumerator numerator denominator * 536870912) denominator
    4503599627370496 ≤ rounded ∧ rounded < 9007199254740992 := by
  dsimp
  have positive : 0 < denominator := by omega
  have coarse := coarseRatioSignificandRange _ _ numeratorNormal denominatorNormal
  rw [← normalizedF64NearestEvenThenF32Chop _ _ positive denominatorNormal.2] at coarse
  constructor
  · have lower := (Nat.le_div_iff_mul_le (by decide : 0 < 536870912)).1 coarse.1
    omega
  · have upper := (Nat.div_lt_iff_lt_mul (by decide : 0 < 536870912)).1 coarse.2
    omega

private theorem normalizedRatioRoundedBinary64
    (numerator denominator : Nat)
    (numeratorNormal : 8388608 ≤ numerator ∧ numerator < 16777216)
    (denominatorNormal : 8388608 ≤ denominator ∧ denominator < 16777216) :
    let significand := gridRoundEven (coarseRatioNumerator numerator denominator * 536870912) denominator
    Kikizake.Float.round ⟨52, 11⟩ false numerator denominator =
      (if denominator ≤ numerator then 1023 else 1022) * 4503599627370496
        + (significand - 4503599627370496) := by
  have nzN : numerator ≠ 0 := by omega
  have nzD : denominator ≠ 0 := by omega
  have logN : numerator.log2 = 23 := (Nat.log2_eq_iff nzN).2 numeratorNormal
  have logD : denominator.log2 = 23 := (Nat.log2_eq_iff nzD).2 denominatorNormal
  have qRange := fineRatioSignificandRange _ _ numeratorNormal denominatorNormal
  have min52 : min (52 : Int) 1074 = 52 := by decide
  have min53 : min (53 : Int) 1074 = 53 := by decide
  by_cases order : denominator ≤ numerator
  · have opposite : ¬ numerator < denominator := by omega
    simp [coarseRatioNumerator, order, gridRoundEven, Nat.mul_assoc] at qRange
    have noCarry : ¬ (if denominator < 2 * (numerator * 4503599627370496 % denominator) ∨
        2 * (numerator * 4503599627370496 % denominator) = denominator ∧
          numerator * 4503599627370496 / denominator % 2 = 1
        then numerator * 4503599627370496 / denominator + 1
        else numerator * 4503599627370496 / denominator) = 9007199254740992 := Nat.ne_of_lt qRange.2
    simp [Kikizake.Float.round, logN, logD, nzN, Kikizake.Float.pow2, Kikizake.Float.emin,
      Kikizake.Float.bias, coarseRatioNumerator, order, opposite, gridRoundEven, Nat.mul_assoc,
      min52, noCarry, Nat.not_lt.mpr qRange.1]
  · have opposite : numerator < denominator := by omega
    simp [coarseRatioNumerator, order, gridRoundEven, Nat.mul_assoc] at qRange
    have noCarry : ¬ (if denominator < 2 * (numerator * 9007199254740992 % denominator) ∨
        2 * (numerator * 9007199254740992 % denominator) = denominator ∧
          numerator * 9007199254740992 / denominator % 2 = 1
        then numerator * 9007199254740992 / denominator + 1
        else numerator * 9007199254740992 / denominator) = 9007199254740992 := Nat.ne_of_lt qRange.2
    simp [Kikizake.Float.round, logN, logD, nzN, Kikizake.Float.pow2, Kikizake.Float.emin,
      Kikizake.Float.bias, coarseRatioNumerator, order, opposite, gridRoundEven, Nat.mul_assoc,
      min53, noCarry, Nat.not_lt.mpr qRange.1]

/-- The exponent adjustment and retained fraction used by the normal,
positive-result arm of `d3dim::x87`. -/
private def chopPositiveNormalWord (word : Nat) : Nat :=
  (((word >>> 52) % 2048) - 896) * 8388608 + (word >>> 29) % 8388608

private theorem chopPositiveNormalEncoding
    (exponent significand : Nat)
    (exponentRange : 897 ≤ exponent ∧ exponent < 1151)
    (significandRange : 4503599627370496 ≤ significand ∧ significand < 9007199254740992) :
    chopPositiveNormalWord (exponent * 4503599627370496 + (significand - 4503599627370496)) =
      (exponent - 896) * 8388608 + (significand / 536870912 - 8388608) := by
  unfold chopPositiveNormalWord
  simp only [Nat.shiftRight_eq_div_pow]
  have expField :
      (exponent * 4503599627370496 + (significand - 4503599627370496)) / 4503599627370496 =
      exponent := by
    rw [Nat.mul_comm exponent 4503599627370496, Nat.mul_add_div (by decide : 0 < 4503599627370496),
      Nat.div_eq_of_lt (by omega : significand - 4503599627370496 < 4503599627370496), Nat.add_zero]
  have fracField :
      (exponent * 4503599627370496 + (significand - 4503599627370496)) / 536870912 % 8388608 =
        significand / 536870912 - 8388608 := by
    have outer : exponent * 4503599627370496 = 536870912 * (exponent * 8388608) := by omega
    have sub : (significand - 4503599627370496) / 536870912 = significand / 536870912 - 8388608 :=
      Nat.sub_mul_div significand 536870912 8388608
    rw [outer, Nat.mul_add_div (by decide : 0 < 536870912), Nat.mul_add_mod_self_right, sub]
    apply Nat.mod_eq_of_lt
    have top : significand / 536870912 < 16777216 := (Nat.div_lt_iff_lt_mul (by decide : 0 < 536870912)).2 significandRange.2
    omega
  change ((
    (exponent * 4503599627370496 + (significand - 4503599627370496)) / 4503599627370496 % 2048
      - 896) * 8388608) +
      ((exponent * 4503599627370496 + (significand - 4503599627370496)) / 536870912) % 8388608 = _
  rw [expField, Nat.mod_eq_of_lt (by omega : exponent < 2048), fracField]

/-- The positive binary32 word the Ramp x87 division computes from these
two binary32 significands. Both input exponents are zero. -/
def normalizedX87Division (numerator denominator : Nat) : Nat :=
  chopPositiveNormalWord (Kikizake.Float.round ⟨52, 11⟩ false numerator denominator)

/-- The fine nearest-even rounding cannot change the coarse truncation. -/
theorem normalized_x87_division_truncates (numerator denominator : Nat)
    (numeratorNormal : 8388608 ≤ numerator ∧ numerator < 16777216)
    (denominatorNormal : 8388608 ≤ denominator ∧ denominator < 16777216) :
    normalizedX87Division numerator denominator =
      (if denominator ≤ numerator then 127 else 126) * 8388608
        + (coarseRatioNumerator numerator denominator / denominator - 8388608) := by
  rw [normalizedX87Division, normalizedRatioRoundedBinary64 _ _ numeratorNormal denominatorNormal]
  rw [chopPositiveNormalEncoding _ _ (by split <;> decide)
      (fineRatioSignificandRange _ _ numeratorNormal denominatorNormal)]
  rw [normalizedF64NearestEvenThenF32Chop _ _ (by omega) denominatorNormal.2]
  split <;> rfl

/-- Before the final multiplication is rounded, the chopped normalized
quotient times the denominator is short by less than one divisor, in
the integer units of the numerator. -/
theorem normalized_x87_product_interval (numerator denominator : Nat)
    (numeratorNormal : 8388608 ≤ numerator ∧ numerator < 16777216)
    (denominatorNormal : 8388608 ≤ denominator ∧ denominator < 16777216) :
    let quotient := normalizedX87Division numerator denominator % 8388608 + 8388608
    denominator * quotient ≤ coarseRatioNumerator numerator denominator ∧
      coarseRatioNumerator numerator denominator < denominator * quotient + denominator := by
  dsimp
  rw [normalized_x87_division_truncates _ _ numeratorNormal denominatorNormal,
    Nat.mul_add_mod_self_right]
  have qRange := coarseRatioSignificandRange _ _ numeratorNormal denominatorNormal
  rw [Nat.mod_eq_of_lt (by omega : coarseRatioNumerator numerator denominator / denominator - 8388608 < 8388608),
    Nat.sub_add_cancel qRange.1]
  exact choppedQuotientProductInterval _ _ (by omega)

private theorem log2_mul_power_of_two (n shift : Nat) (positive : 0 < n) :
    (n * 2 ^ shift).log2 = n.log2 + shift := by
  have nonzero : n ≠ 0 := by omega
  have h := (Nat.log2_eq_iff nonzero).1 (rfl : n.log2 = n.log2)
  have productNonzero : n * 2 ^ shift ≠ 0 := Nat.ne_of_gt (Nat.mul_pos positive (Nat.pow_pos (by decide : 0 < 2)))
  apply (Nat.log2_eq_iff productNonzero).2
  constructor
  · rw [Nat.pow_add]
    exact Nat.mul_le_mul_right _ h.1
  · rw [show n.log2 + shift + 1 = n.log2 + 1 + shift by omega, Nat.pow_add]
    exact Nat.mul_lt_mul_of_pos_right h.2 (Nat.pow_pos (by decide : 0 < 2))

private theorem grid_round_even_common_factor (n d factor : Nat) (positive : 0 < factor) :
    gridRoundEven (factor * n) (factor * d) = gridRoundEven n d := by
  unfold gridRoundEven
  simp only [Nat.mul_div_mul_left _ _ positive, Nat.mul_mod_mul_left,
    Nat.mul_left_comm 2 factor, Nat.mul_lt_mul_left positive, Nat.mul_left_cancel_iff positive]

/-- The quotient's first candidate exponent after scaling both operands.
The normalization comparison depends only on the original significands. -/
private theorem scaled_ratio_normalization_comparison
    (n d ns ds : Nat) :
    let delta : Int := (ns : Int) - (ds : Int)
    (n * 2 ^ ns) * (Kikizake.Float.pow2 delta).2 <
      (d * 2 ^ ds) * (Kikizake.Float.pow2 delta).1 ↔ n < d := by
  dsimp
  by_cases order : ds ≤ ns
  · have nonnegative : 0 ≤ (ns : Int) - (ds : Int) := by omega
    simp only [Kikizake.Float.pow2, nonnegative, ite_true, Int.toNat_sub, Nat.mul_one]
    have powers : 2 ^ ds * 2 ^ (ns - ds) = 2 ^ ns := by
      rw [← Nat.pow_add]
      congr 1
      omega
    rw [Nat.mul_assoc, powers]
    exact Nat.mul_lt_mul_right (Nat.pow_pos (by decide : 0 < 2))
  · have negative : ¬ 0 ≤ (ns : Int) - (ds : Int) := by omega
    have reverse : -((ns : Int) - (ds : Int)) = (ds : Int) - (ns : Int) := by omega
    simp only [Kikizake.Float.pow2, negative, ite_false, reverse, Int.toNat_sub, Nat.mul_one]
    have powers : 2 ^ ns * 2 ^ (ds - ns) = 2 ^ ds := by
      rw [← Nat.pow_add]
      congr 1
      omega
    rw [Nat.mul_assoc, powers]
    exact Nat.mul_lt_mul_right (Nat.pow_pos (by decide : 0 < 2))

private theorem grid_round_on_scaled_ratio (n d ns ds precision : Nat) :
    let exponent : Int := (ns : Int) - (ds : Int) - (precision : Int)
    let a := n * 2 ^ ns
    let b := d * 2 ^ ds
    let pair := if 0 ≤ exponent then (a, b * 2 ^ exponent.toNat) else (a * 2 ^ (-exponent).toNat, b)
    gridRoundEven pair.1 pair.2 = gridRoundEven (n * 2 ^ precision) d := by
  dsimp
  let e : Int := (ns : Int) - (ds : Int) - (precision : Int)
  change gridRoundEven (if 0 ≤ e then (n * 2 ^ ns, d * 2 ^ ds * 2 ^ e.toNat)
    else (n * 2 ^ ns * 2 ^ (-e).toNat, d * 2 ^ ds)).1
    (if 0 ≤ e then (n * 2 ^ ns, d * 2 ^ ds * 2 ^ e.toNat)
    else (n * 2 ^ ns * 2 ^ (-e).toNat, d * 2 ^ ds)).2 = _
  by_cases positive : 0 ≤ e
  · have cast := Int.toNat_of_nonneg positive
    have hn : ns = precision + (ds + e.toNat) := by dsimp [e] at cast; omega
    simp only [positive, ite_true]
    have numerator : n * 2 ^ ns = 2 ^ (ds + e.toNat) * (n * 2 ^ precision) := by
      rw [hn, Nat.pow_add]
      ac_rfl
    have denominator : d * 2 ^ ds * 2 ^ e.toNat = 2 ^ (ds + e.toNat) * d := by
      rw [Nat.pow_add]
      ac_rfl
    rw [numerator, denominator, grid_round_even_common_factor _ _ _ (Nat.pow_pos (by decide : 0 < 2))]
  · have neg : 0 ≤ -e := by omega
    have cast := Int.toNat_of_nonneg neg
    have hn : ns + (-e).toNat = ds + precision := by dsimp [e] at cast; omega
    simp only [positive, ite_false]
    have numerator : n * 2 ^ ns * 2 ^ (-e).toNat = 2 ^ ds * (n * 2 ^ precision) := by
      rw [Nat.mul_assoc, ← Nat.pow_add, hn, Nat.pow_add]
      ac_rfl
    rw [numerator, Nat.mul_comm d, grid_round_even_common_factor _ _ _ (Nat.pow_pos (by decide : 0 < 2))]

/-- For a positive normal result, scaling either significand by a power of
two changes the exponent field alone in the binary64 rounding mirror. -/
private theorem scaled_ratio_rounded_binary64
    (n d ns ds : Nat)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (normalResult : 897 ≤ (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    let field := ((ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022)).toNat
    let rounded := gridRoundEven (coarseRatioNumerator n d * 536870912) d
    Kikizake.Float.round ⟨52,11⟩ false (n * 2 ^ ns) (d * 2 ^ ds) =
      field * 4503599627370496 + (rounded - 4503599627370496) := by
  let a := n * 2 ^ ns
  let b := d * 2 ^ ds
  let delta : Int := (ns : Int) - (ds : Int)
  let k : Nat := if d ≤ n then 52 else 53
  let e : Int := delta - (k : Int)
  let significand := gridRoundEven (coarseRatioNumerator n d * 536870912) d
  have ae : 0 < a := Nat.mul_pos (by omega) (Nat.pow_pos (by decide : 0 < 2))
  have de : 0 < d := by omega
  have logN : n.log2 = 23 := (Nat.log2_eq_iff (by omega : n ≠ 0)).2 nNormal
  have logD : d.log2 = 23 := (Nat.log2_eq_iff (by omega : d ≠ 0)).2 dNormal
  have logs : (a.log2 : Int) - (b.log2 : Int) = delta := by
    dsimp [a,b,delta]
    rw [log2_mul_power_of_two _ _ (by omega), log2_mul_power_of_two _ _ de, logN, logD]
    omega
  have normalized :
      (if a * (Kikizake.Float.pow2 delta).2 < b * (Kikizake.Float.pow2 delta).1
        then delta - 1 else delta) - 52 = e := by
    have comparison : a * (Kikizake.Float.pow2 delta).2 < b * (Kikizake.Float.pow2 delta).1 ↔ n < d :=
      scaled_ratio_normalization_comparison n d ns ds
    simp only [comparison]
    dsimp [e,k]
    by_cases h : d ≤ n
    · simp [h, show ¬ n < d by omega]
    · simp [h, show n < d by omega]
      omega
  have field : e + 1023 + 52 = delta + (if d ≤ n then 1023 else 1022) := by
    dsimp [e,k]
    split <;> omega
  have bounded : 897 ≤ e + 1023 + 52 ∧ e + 1023 + 52 < 1151 := by
    rw [field]
    exact normalResult
  have exponentMin : max e (Kikizake.Float.emin ⟨52,11⟩) = e := by
    apply Int.max_eq_left
    change -1074 ≤ e
    omega
  have fineScale : coarseRatioNumerator n d * 536870912 = n * 2 ^ k := by
    dsimp [coarseRatioNumerator,k]
    split <;> omega
  have scale := grid_round_on_scaled_ratio n d ns ds k
  have range : 4503599627370496 ≤ significand ∧ significand < 9007199254740992 :=
    fineRatioSignificandRange _ _ nNormal dNormal
  change Kikizake.Float.round ⟨52, 11⟩ false a b =
    (delta + (if d ≤ n then 1023 else 1022)).toNat * 4503599627370496 + (significand - 4503599627370496)
  unfold Kikizake.Float.round
  simp only [Bool.false_eq_true, ite_false, Nat.zero_add, Nat.ne_of_gt ae, logs]
  simp only [show ((52 : Nat) : Int) = 52 by rfl, normalized, exponentMin]
  change (let inputs := if 0 ≤ e then (a, b * 2 ^ e.toNat) else (a * 2 ^ (-e).toNat, b)
    let raw := gridRoundEven inputs.1 inputs.2
    let (m, exponent) := if raw = 9007199254740992 then (4503599627370496, e + 1) else (raw,e)
    if exponent + 52 > 1023 then Kikizake.Float.inf ⟨52, 11⟩
    else if m < 4503599627370496 then m
    else (exponent + 1023 + 52).toNat * 4503599627370496 + (m - 4503599627370496)) = _
  have grid :
      let inputs := if 0 ≤ e then (a, b * 2 ^ e.toNat) else (a * 2 ^ (-e).toNat, b)
      gridRoundEven inputs.1 inputs.2 = significand := by
    dsimp [e,delta,a,b,significand]
    rw [fineScale]
    exact scale
  simp only [grid, Nat.ne_of_lt range.2, ite_false, Nat.not_lt.mpr range.1,
    show ¬ e + 52 > 1023 by omega, field]

private theorem scaled_ratio_chopped_binary32
    (n d ns ds : Nat)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (normalResult : 897 ≤ (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    let field := ((ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022)).toNat
    chopPositiveNormalWord (Kikizake.Float.round ⟨52,11⟩ false (n * 2 ^ ns) (d * 2 ^ ds)) =
      (field - 896) * 8388608 + (coarseRatioNumerator n d / d - 8388608) := by
  dsimp
  rw [scaled_ratio_rounded_binary64 _ _ _ _ nNormal dNormal normalResult]
  have expRange : 897 ≤ ((ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022)).toNat ∧
      ((ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022)).toNat < 1151 := by omega
  rw [chopPositiveNormalEncoding _ _ expRange (fineRatioSignificandRange _ _ nNormal dNormal),
    normalizedF64NearestEvenThenF32Chop _ _ (by omega) dNormal.2]

/-- Widen a positive normal binary32 value to its exact binary64 word. -/
private def widenNormalToBinary64 (significand exponent : Nat) : Nat :=
  (exponent + 896) * 4503599627370496 + (significand - 8388608) * 536870912

private theorem widened_normal_significand_and_exponent
    (m e : Nat) (normal : 8388608 ≤ m ∧ m < 16777216)
    (expRange : 1 ≤ e ∧ e ≤ 254) :
    Kikizake.Float.sign ⟨52,11⟩ (widenNormalToBinary64 m e) = false ∧
    Kikizake.Float.isNaN ⟨52,11⟩ (widenNormalToBinary64 m e) = false ∧
    Kikizake.Float.isInf ⟨52,11⟩ (widenNormalToBinary64 m e) = false ∧
    Kikizake.Float.sig ⟨52,11⟩ (widenNormalToBinary64 m e) = m * 536870912 ∧
    Kikizake.Float.ex ⟨52,11⟩ (widenNormalToBinary64 m e) = (e : Int) - 179 := by
  let bits := widenNormalToBinary64 m e
  have fraction : (m - 8388608) * 536870912 < 4503599627370496 := by omega
  have expField : Kikizake.Float.expField ⟨52,11⟩ bits = e + 896 := by
    unfold Kikizake.Float.expField
    rw [Nat.shiftRight_eq_div_pow]
    change ((e + 896) * 4503599627370496 + (m - 8388608) * 536870912) /
        4503599627370496 % 2048 = _
    rw [Nat.mul_comm (e + 896), Nat.mul_add_div (by decide : 0 < 4503599627370496),
      Nat.div_eq_of_lt fraction, Nat.add_zero, Nat.mod_eq_of_lt (by omega : e + 896 < 2048)]
  have frac : Kikizake.Float.frac ⟨52,11⟩ bits = (m - 8388608) * 536870912 := by
    change ((e + 896) * 4503599627370496 + (m - 8388608) * 536870912) % 4503599627370496 = _
    rw [Nat.mul_add_mod_self_right, Nat.mod_eq_of_lt fraction]
  have sign : Kikizake.Float.sign ⟨52,11⟩ bits = false := by
    unfold Kikizake.Float.sign
    rw [Nat.shiftRight_eq_div_pow]
    have top : bits < 9223372036854775808 := by
      calc
        bits < (e + 896) * 4503599627370496 + 4503599627370496 := Nat.add_lt_add_left fraction _
        _ = (e + 897) * 4503599627370496 := by
          change _ = ((e + 896) + 1) * 4503599627370496
          simp only [Nat.add_mul, Nat.one_mul]
        _ ≤ 1151 * 4503599627370496 := Nat.mul_le_mul_right _ (by omega)
        _ < 9223372036854775808 := by decide
    change (bits / 9223372036854775808 % 2 == 1) = false
    rw [Nat.div_eq_of_lt top]
    rfl
  change Kikizake.Float.sign ⟨52,11⟩ bits = false ∧
    Kikizake.Float.isNaN ⟨52,11⟩ bits = false ∧
    Kikizake.Float.isInf ⟨52,11⟩ bits = false ∧
    Kikizake.Float.sig ⟨52,11⟩ bits = m * 536870912 ∧
    Kikizake.Float.ex ⟨52,11⟩ bits = (e : Int) - 179
  simp [Kikizake.Float.sig, Kikizake.Float.ex, Kikizake.Float.isNaN, Kikizake.Float.isInf,
    Kikizake.Float.bias, sign, expField, frac]
  omega


private theorem finite_nonzero_div_uses_exact_ratio (F : Kikizake.Float.Fmt) (x y : Nat)
    (notNanX : Kikizake.Float.isNaN F x = false)
    (notNanY : Kikizake.Float.isNaN F y = false)
    (notInfX : Kikizake.Float.isInf F x = false)
    (notInfY : Kikizake.Float.isInf F y = false)
    (denNonzero : Kikizake.Float.sig F y ≠ 0) :
    let difference := Kikizake.Float.ex F x - Kikizake.Float.ex F y
    Kikizake.Float.div F x y =
      Kikizake.Float.round F (Kikizake.Float.sign F x != Kikizake.Float.sign F y)
        (Kikizake.Float.sig F x * (Kikizake.Float.pow2 difference).1)
        (Kikizake.Float.sig F y * (Kikizake.Float.pow2 difference).2) := by
  simp only [Kikizake.Float.div, notNanX, notNanY, notInfX, notInfY, Bool.or_self,
    Bool.false_eq_true, ite_false, denNonzero]

/-- Recover the exact rational submitted to binary64 rounding after both
normal binary32 inputs have been widened. -/
private theorem widened_division_rounds_the_scaled_ratio
    (n d ne de : Nat)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (nRange : 1 ≤ ne ∧ ne ≤ 254)
    (dRange : 1 ≤ de ∧ de ≤ 254) :
    Kikizake.Float.div ⟨52,11⟩ (widenNormalToBinary64 n ne) (widenNormalToBinary64 d de) =
      Kikizake.Float.round ⟨52,11⟩ false
        (n * 536870912 * (Kikizake.Float.pow2 ((ne : Int) - (de : Int))).1)
        (d * 536870912 * (Kikizake.Float.pow2 ((ne : Int) - (de : Int))).2) := by
  obtain ⟨nSign, nNaN, nInf, nSig, nExp⟩ := widened_normal_significand_and_exponent _ _ nNormal nRange
  obtain ⟨dSign, dNaN, dInf, dSig, dExp⟩ := widened_normal_significand_and_exponent _ _ dNormal dRange
  have nz : ¬ d * 536870912 = 0 := by omega
  have exDiff : (ne : Int) - 179 - ((de : Int) - 179) = (ne : Int) - (de : Int) := by omega
  rw [finite_nonzero_div_uses_exact_ratio _ _ _ nNaN dNaN nInf dInf (by rw [dSig]; exact nz)]
  rw [nSign, dSign, nSig, dSig, nExp, dExp, exDiff]
  rw [show (false != false) = false by decide]


/-- The normal result of binary64 division followed by the x87 chop,
starting from two widened positive normal binary32 operands. -/
def scaledX87Division (n d ne de : Nat) : Nat :=
  chopPositiveNormalWord
    (Kikizake.Float.div ⟨52,11⟩ (widenNormalToBinary64 n ne) (widenNormalToBinary64 d de))

/-- The exact binary64 model division of two widened normal binary32
operands, followed by the model's exponent adjustment and chop. -/
theorem scaled_x87_division_truncates (n d ne de : Nat)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (nRange : 1 ≤ ne ∧ ne ≤ 254)
    (dRange : 1 ≤ de ∧ de ≤ 254)
    (normalResult : 897 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    let field := ((ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022)).toNat
    scaledX87Division n d ne de =
      (field - 896) * 8388608 + (coarseRatioNumerator n d / d - 8388608) := by
  rw [scaledX87Division, widened_division_rounds_the_scaled_ratio _ _ _ _ nNormal dNormal nRange dRange]
  by_cases order : de ≤ ne
  · have nonnegative : 0 ≤ (ne : Int) - (de : Int) := by omega
    have shift : ((29 + (ne - de) : Nat) : Int) - ((29 : Nat) : Int) = (ne : Int) - (de : Int) := by omega
    simp only [Kikizake.Float.pow2, nonnegative, ite_true, Int.toNat_sub, Nat.mul_one]
    have scale : n * 536870912 * 2 ^ (ne-de) = n * 2 ^ (29 + (ne-de)) := by
      rw [Nat.mul_assoc, Nat.pow_add]
    rw [scale, show d * 536870912 = d * 2 ^ 29 from rfl]
    have fit : 897 ≤ ((29 + (ne - de) : Nat) : Int) - ((29 : Nat) : Int) + (if d ≤ n then 1023 else 1022) ∧
        ((29 + (ne - de) : Nat) : Int) - ((29 : Nat) : Int) + (if d ≤ n then 1023 else 1022) < 1151 := by
      rw [shift]; exact normalResult
    have outcome := scaled_ratio_chopped_binary32 n d (29 + (ne-de)) 29 nNormal dNormal fit
    dsimp only at outcome
    rw [shift] at outcome
    exact outcome
  · have negative : ¬ 0 ≤ (ne : Int) - (de : Int) := by omega
    have rev : -((ne : Int) - (de : Int)) = (de : Int) - (ne : Int) := by omega
    have shift : ((29 : Nat) : Int) - ((29 + (de - ne) : Nat) : Int) = (ne : Int) - (de : Int) := by omega
    simp only [Kikizake.Float.pow2, negative, ite_false, rev, Int.toNat_sub, Nat.mul_one]
    have scale : d * 536870912 * 2 ^ (de-ne) = d * 2 ^ (29 + (de-ne)) := by
      rw [Nat.mul_assoc, Nat.pow_add]
    rw [scale, show n * 536870912 = n * 2 ^ 29 from rfl]
    have fit : 897 ≤ ((29 : Nat) : Int) - ((29 + (de - ne) : Nat) : Int) + (if d ≤ n then 1023 else 1022) ∧
        ((29 : Nat) : Int) - ((29 + (de - ne) : Nat) : Int) + (if d ≤ n then 1023 else 1022) < 1151 := by
      rw [shift]; exact normalResult
    have outcome := scaled_ratio_chopped_binary32 n d 29 (29 + (de-ne)) nNormal dNormal fit
    dsimp only at outcome
    rw [shift] at outcome
    exact outcome

private theorem normalized_dyadic_significand (m : Nat) (pos : 0 < m) (small : m < 2 ^ 53) :
    let shift := 52 - m.log2
    m.log2 ≤ 52 ∧ 2 ^ 52 ≤ m * 2 ^ shift ∧ m * 2 ^ shift < 2 ^ 53 := by
  let l := m.log2
  let shift := 52 - l
  have logBounds := (Nat.log2_eq_iff (Nat.ne_of_gt pos)).1 (rfl : m.log2 = m.log2)
  have logRange : l ≤ 52 := by
    by_cases inRange : l ≤ 52
    · exact inRange
    · have big := Nat.pow_le_pow_right (by decide : 0 < 2) (show 53 ≤ l by omega)
      change 2 ^ l ≤ m ∧ _ at logBounds
      omega
  have shiftSum : l + shift = 52 := by dsimp [shift]; omega
  have shiftNext : l + 1 + shift = 53 := by omega
  have lower : 2 ^ 52 ≤ m * 2 ^ shift := by
    rw [← shiftSum, Nat.pow_add]
    exact Nat.mul_le_mul_right _ logBounds.1
  have upper : m * 2 ^ shift < 2 ^ 53 := by
    rw [← shiftNext, Nat.pow_add]
    exact Nat.mul_lt_mul_of_pos_right logBounds.2 (Nat.pow_pos (by decide))
  exact ⟨logRange, lower, upper⟩

/-- Binary64 represents this positive dyadic exactly. Both the significand
and the scale bounds include the exact product of finite binary32 values
whose individual binary32 significands have at most 24 bits. -/
private theorem dyadic_round_binary64_exact (m k : Nat)
    (pos : 0 < m) (small : m < 2 ^ 53) (scale : k ≤ 1022) :
    let shift := 52 - m.log2
    let field := ((m.log2 : Int) - k + 1023).toNat
    Kikizake.Float.round ⟨52,11⟩ false m (2 ^ k) =
      field * 2 ^ 52 + (m * 2 ^ shift - 2 ^ 52) := by
  let l := m.log2
  let shift := 52 - l
  let delta : Int := (l : Int) - k
  let q : Int := delta - 52
  have logBounds := (Nat.log2_eq_iff (Nat.ne_of_gt pos)).1 (rfl : m.log2 = m.log2)
  obtain ⟨logRange, normalizedLower, normalizedUpper⟩ := normalized_dyadic_significand m pos small
  change l ≤ 52 at logRange
  change 2 ^ 52 ≤ m * 2 ^ shift at normalizedLower
  change m * 2 ^ shift < 2 ^ 53 at normalizedUpper
  have denLog : (2 ^ k).log2 = k := by
    simp
  have logs : (m.log2 : Int) - ((2 ^ k).log2 : Int) = delta := by
    rw [denLog]
  have compare : ¬ m * (Kikizake.Float.pow2 delta).2 < 2 ^ k * (Kikizake.Float.pow2 delta).1 := by
    apply Nat.not_lt.mpr
    have low := logBounds.1
    by_cases hk : k ≤ l
    · have sign : 0 ≤ delta := by dsimp [delta]; omega
      have diff : delta.toNat = l - k := by dsimp [delta]; omega
      simp only [Kikizake.Float.pow2, sign, ite_true, diff, Nat.mul_one, ← Nat.pow_add]
      rw [show k + (l - k) = l by omega]
      exact low
    · have sign : ¬ 0 ≤ delta := by dsimp [delta]; omega
      have diff : (-delta).toNat = k - l := by dsimp [delta]; omega
      simp only [Kikizake.Float.pow2, sign, ite_false, diff, Nat.mul_one]
      calc
        2 ^ k = 2 ^ l * 2 ^ (k - l) := by
          rw [← Nat.pow_add, show l + (k - l) = k by omega]
        _ ≤ m * 2 ^ (k - l) := Nat.mul_le_mul_right _ low
  have emin : max q (Kikizake.Float.emin ⟨52,11⟩) = q := by
    apply Int.max_eq_left
    change -1074 ≤ q
    dsimp [q,delta]; omega
  have fit : ¬ q + 52 > 1023 := by dsimp [q,delta]; omega
  have field : q + 1023 + 52 = delta + 1023 := by omega
  have exponent : (-q).toNat = k + shift := by dsimp [q,delta,shift]; omega
  have roundOne (n : Nat) : gridRoundEven n 1 = n := by
    simp only [gridRoundEven, Nat.mod_one, Nat.div_one, Nat.mul_zero]
    split <;> omega
  have grid : (let inputs := if 0 ≤ q then (m, 2 ^ k * 2 ^ q.toNat)
        else (m * 2 ^ (-q).toNat, 2 ^ k)
      gridRoundEven inputs.1 inputs.2) = m * 2 ^ shift := by
    by_cases zero : 0 ≤ q
    · have h : k = 0 ∧ shift = 0 ∧ q = 0 := by dsimp [q,delta,shift] at *; omega
      simp [h.1, h.2.1, h.2.2, roundOne]
    · simp only [zero, ite_false, exponent, Nat.pow_add]
      calc
        _ = gridRoundEven (2 ^ k * (m * 2 ^ shift)) (2 ^ k * 1) := by
          rw [Nat.mul_one]
          congr 1
          ac_rfl
        _ = m * 2 ^ shift := by
          rw [grid_round_even_common_factor _ _ _ (Nat.pow_pos (by decide : 0 < 2)), roundOne]
  change Kikizake.Float.round ⟨52,11⟩ false m (2 ^ k) =
    (delta + 1023).toNat * 4503599627370496 + (m * 2 ^ shift - 4503599627370496)
  unfold Kikizake.Float.round
  simp only [Bool.false_eq_true, ite_false, Nat.zero_add, Nat.ne_of_gt pos, logs, compare,
    show delta - ((52 : Nat) : Int) = q by rfl, emin]
  change (let inputs := if 0 ≤ q then (m, 2 ^ k * 2 ^ q.toNat)
      else (m * 2 ^ (-q).toNat, 2 ^ k)
    let raw := gridRoundEven inputs.1 inputs.2
    let (s, e) := if raw = 9007199254740992 then (4503599627370496, q + 1) else (raw, q)
    if e + 52 > 1023 then Kikizake.Float.inf ⟨52,11⟩
    else if s < 4503599627370496 then s
    else (e + 1023 + 52).toNat * 4503599627370496 + (s - 4503599627370496)) = _
  simp only [grid, Nat.ne_of_lt normalizedUpper, ite_false, fit, Nat.not_lt.mpr normalizedLower, field]


/-- Powers of two common to the exact numerator and denominator leave both
the normalization and the nearest-even rounding decision unchanged. -/
private theorem round_common_power_of_two (F : Kikizake.Float.Fmt)
    (a b shift : Nat) (aPos : 0 < a) (bPos : 0 < b) (sign : Bool) :
    Kikizake.Float.round F sign (a * 2 ^ shift) (b * 2 ^ shift) =
      Kikizake.Float.round F sign a b := by
  have factor : 0 < 2 ^ shift := Nat.pow_pos (by decide)
  have numeratorPos : a * 2 ^ shift ≠ 0 := Nat.ne_of_gt (Nat.mul_pos aPos factor)
  have logs : (((a * 2 ^ shift).log2 : Nat) : Int) - (((b * 2 ^ shift).log2 : Nat) : Int) =
      (a.log2 : Int) - (b.log2 : Int) := by
    rw [log2_mul_power_of_two _ _ aPos, log2_mul_power_of_two _ _ bPos]
    omega
  let d : Int := (a.log2 : Int) - (b.log2 : Int)
  have cmp : (a * 2 ^ shift) * (Kikizake.Float.pow2 d).2 <
      (b * 2 ^ shift) * (Kikizake.Float.pow2 d).1 ↔
      a * (Kikizake.Float.pow2 d).2 < b * (Kikizake.Float.pow2 d).1 := by
    rw [Nat.mul_right_comm a, Nat.mul_right_comm b, Nat.mul_lt_mul_right factor]
  let q := max ((if a * (Kikizake.Float.pow2 d).2 < b * (Kikizake.Float.pow2 d).1
    then d - 1 else d) - F.m) (Kikizake.Float.emin F)
  have grid : (let pair := if 0 ≤ q then (a * 2 ^ shift, b * 2 ^ shift * 2 ^ q.toNat)
        else (a * 2 ^ shift * 2 ^ (-q).toNat, b * 2 ^ shift)
      gridRoundEven pair.1 pair.2) =
      (let pair := if 0 ≤ q then (a, b * 2 ^ q.toNat) else (a * 2 ^ (-q).toNat, b)
      gridRoundEven pair.1 pair.2) := by
    by_cases positive : 0 ≤ q
    · simp only [positive, ite_true]
      rw [Nat.mul_comm a, show b * 2 ^ shift * 2 ^ q.toNat = 2 ^ shift * (b * 2 ^ q.toNat) by ac_rfl,
        grid_round_even_common_factor _ _ _ factor]
    · simp only [positive, ite_false]
      rw [Nat.mul_comm b, show a * 2 ^ shift * 2 ^ (-q).toNat = 2 ^ shift * (a * 2 ^ (-q).toNat) by ac_rfl,
        grid_round_even_common_factor _ _ _ factor]
  have normalization :
      (if a * 2 ^ shift * (Kikizake.Float.pow2
          ((a.log2 : Int) - (b.log2 : Int))).2 <
          b * 2 ^ shift * (Kikizake.Float.pow2 ((a.log2 : Int) - (b.log2 : Int))).1
        then (a.log2 : Int) - (b.log2 : Int) - 1 else (a.log2 : Int) - (b.log2 : Int)) =
      (if a * (Kikizake.Float.pow2 ((a.log2 : Int) - (b.log2 : Int))).2 <
          b * (Kikizake.Float.pow2 ((a.log2 : Int) - (b.log2 : Int))).1
        then (a.log2 : Int) - (b.log2 : Int) - 1 else (a.log2 : Int) - (b.log2 : Int)) := by
    change (if a * 2 ^ shift * (Kikizake.Float.pow2 d).2 <
        b * 2 ^ shift * (Kikizake.Float.pow2 d).1 then d - 1 else d) =
      (if a * (Kikizake.Float.pow2 d).2 < b * (Kikizake.Float.pow2 d).1 then d - 1 else d)
    simp only [cmp]
  unfold Kikizake.Float.round
  simp only [numeratorPos, Nat.ne_of_gt aPos, ite_false, logs, normalization]
  let pack (raw : Nat) :=
    let (m, e) := if raw = 2 ^ (F.m + 1) then (2 ^ F.m, q + 1) else (raw, q)
    let sb := if sign then Kikizake.Float.sbit F else 0
    if e + F.m > (Kikizake.Float.bias F : Int) then sb + Kikizake.Float.inf F
    else if m < 2 ^ F.m then sb + m
    else sb + (e + Kikizake.Float.bias F + F.m).toNat * 2 ^ F.m + (m - 2 ^ F.m)
  exact congrArg pack grid


private theorem finite_mul_uses_exact_product (F : Kikizake.Float.Fmt) (x y : Nat)
    (xNaN : Kikizake.Float.isNaN F x = false) (yNaN : Kikizake.Float.isNaN F y = false)
    (xInf : Kikizake.Float.isInf F x = false) (yInf : Kikizake.Float.isInf F y = false) :
    let scale := Kikizake.Float.pow2 (Kikizake.Float.ex F x + Kikizake.Float.ex F y)
    Kikizake.Float.mul F x y = Kikizake.Float.round F
      (Kikizake.Float.sign F x != Kikizake.Float.sign F y)
      (Kikizake.Float.sig F x * Kikizake.Float.sig F y * scale.1) scale.2 := by
  simp [Kikizake.Float.mul, xNaN, yNaN, xInf, yInf]

private def widenedRampProduct (m n em en : Nat) : Nat :=
  Kikizake.Float.mul ⟨52,11⟩ (widenNormalToBinary64 m em) (widenNormalToBinary64 n en)

/-- The widened slope and positive row offset multiply exactly in binary64.
The binary32 input words are normal, and the product of their unnormalized
significands uses fewer than 53 bits. The exponent bound includes Ramp's
finite slope and on-target row offset. -/
theorem widened_ramp_product_is_exact (m n em en : Nat)
    (mNormal : 8388608 ≤ m ∧ m < 16777216)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (mRange : 1 ≤ em ∧ em ≤ 254)
    (nRange : 1 ≤ en ∧ en ≤ 254)
    (exponentBound : em + en ≤ 300) :
    let product := m * n
    let field := ((product.log2 : Int) - (300 - (em + en) : Nat) + 1023).toNat
    widenedRampProduct m n em en =
      field * 4503599627370496 + (product * 2 ^ (52 - product.log2) - 4503599627370496) := by
  obtain ⟨mSign, mNaN, mInf, mSig, mExp⟩ :=
    widened_normal_significand_and_exponent _ _ mNormal mRange
  obtain ⟨nSign, nNaN, nInf, nSig, nExp⟩ :=
    widened_normal_significand_and_exponent _ _ nNormal nRange
  let k := 300 - (em + en)
  have shift : (em : Int) - 179 + ((en : Int) - 179) = -(k : Int) - 58 := by
    dsimp [k]
    omega
  have negative : ¬ 0 ≤ -(k : Int) - 58 := by omega
  have shiftNat : (-(-(k : Int) - 58)).toNat = k + 58 := by omega
  have pos : 0 < m * n := Nat.mul_pos (by omega) (by omega)
  have fit : m * n < 2 ^ 53 := by
    calc
      m * n ≤ 16777216 * 16777216 := Nat.mul_le_mul (by omega) (by omega)
      _ < 2 ^ 53 := by decide
  have factoring : m * 536870912 * (n * 536870912) = (m * n) * 2 ^ 58 := by
    rw [show 2 ^ 58 = 536870912 * 536870912 by decide]
    ac_rfl
  unfold widenedRampProduct
  rw [finite_mul_uses_exact_product _ _ _ mNaN nNaN mInf nInf, mSign, nSign, mSig, nSig, mExp, nExp, shift]
  simp only [show (false != false) = false by decide, Kikizake.Float.pow2, negative, ite_false,
    shiftNat, Nat.mul_one, factoring, Nat.pow_add]
  rw [round_common_power_of_two _ _ _ _ pos (Nat.pow_pos (by decide))]
  exact dyadic_round_binary64_exact _ _ pos fit (by dsimp [k]; omega)

/-- Decode an already normalized positive binary64 word. -/
private theorem binary64_positive_normal_sig_ex (m e : Nat)
    (normal : 4503599627370496 ≤ m ∧ m < 9007199254740992)
    (expRange : 1 ≤ e ∧ e < 2047) :
    let bits := e * 4503599627370496 + (m - 4503599627370496)
    Kikizake.Float.sig ⟨52,11⟩ bits = m ∧ Kikizake.Float.ex ⟨52,11⟩ bits = (e : Int) - 1075 := by
  let bits := e * 4503599627370496 + (m - 4503599627370496)
  have fraction : m - 4503599627370496 < 4503599627370496 := by omega
  have expField : Kikizake.Float.expField ⟨52,11⟩ bits = e := by
    unfold Kikizake.Float.expField
    rw [Nat.shiftRight_eq_div_pow]
    change (e * 4503599627370496 + (m - 4503599627370496)) / 4503599627370496 % 2048 = _
    rw [Nat.mul_comm e, Nat.mul_add_div (by decide : 0 < 4503599627370496),
      Nat.div_eq_of_lt fraction, Nat.add_zero, Nat.mod_eq_of_lt (by omega : e < 2048)]
  have frac : Kikizake.Float.frac ⟨52,11⟩ bits = m - 4503599627370496 := by
    change (e * 4503599627370496 + (m - 4503599627370496)) % 4503599627370496 = _
    rw [Nat.mul_add_mod_self_right, Nat.mod_eq_of_lt fraction]
  change Kikizake.Float.sig ⟨52,11⟩ bits = m ∧ Kikizake.Float.ex ⟨52,11⟩ bits = (e : Int) - 1075
  simp only [Kikizake.Float.sig, Kikizake.Float.ex, expField, frac, Nat.ne_of_gt expRange.1, ite_false]
  change m - 4503599627370496 + 4503599627370496 = m ∧ (e : Int) - 1023 - 52 = (e : Int) - 1075
  omega

/-- Round a positive, finite binary64 value to binary32. -/
private def narrowPositiveBinary64 (x : Nat) : Nat :=
  let F : Kikizake.Float.Fmt := ⟨52,11⟩
  let s := Kikizake.Float.pow2 (Kikizake.Float.ex F x)
  Kikizake.Float.round ⟨23,8⟩ false (Kikizake.Float.sig F x * s.1) s.2

/-- Exact widening and multiplication before a binary32 cast preserve the
same exact dyadic passed to final rounding. -/
private theorem narrow_rounded_dyadic_binary64 (m k : Nat)
    (pos : 0 < m) (small : m < 2 ^ 53) (scale : k ≤ 1022) :
    narrowPositiveBinary64 (Kikizake.Float.round ⟨52,11⟩ false m (2 ^ k)) =
      Kikizake.Float.round ⟨23,8⟩ false m (2 ^ k) := by
  let l := m.log2
  let shift := 52 - l
  let e : Int := (l : Int) - k + 1023
  let n := m * 2 ^ shift
  obtain ⟨logRange, normalizedLower, normalizedUpper⟩ := normalized_dyadic_significand m pos small
  change l ≤ 52 at logRange
  change 2 ^ 52 ≤ n at normalizedLower
  change n < 2 ^ 53 at normalizedUpper
  have eRange : 1 ≤ e.toNat ∧ e.toNat < 2047 := by dsimp [e]; omega
  obtain ⟨outSig, outExp⟩ := binary64_positive_normal_sig_ex n e.toNat
    ⟨normalizedLower, normalizedUpper⟩ eRange
  have castExp : (e.toNat : Int) - 1075 = -((k + shift : Nat) : Int) := by dsimp [e,shift]; omega
  have normalized : Kikizake.Float.round ⟨52,11⟩ false m (2 ^ k) =
      e.toNat * 4503599627370496 + (n - 4503599627370496) :=
    dyadic_round_binary64_exact m k pos small scale
  rw [normalized]
  unfold narrowPositiveBinary64
  dsimp only
  rw [outSig, outExp, castExp]
  by_cases s : k + shift = 0
  · have kZero : k = 0 := by omega
    have shiftZero : shift = 0 := by omega
    simp [kZero, n, shiftZero, Kikizake.Float.pow2]
  · have neg : ¬ 0 ≤ -((k + shift : Nat) : Int) := by omega
    have shifted : (-(-((k + shift : Nat) : Int))).toNat = k + shift := by omega
    simp only [Kikizake.Float.pow2, neg, ite_false, shifted, Nat.mul_one, n, Nat.pow_add]
    exact round_common_power_of_two _ _ _ _ pos (Nat.pow_pos (by decide : 0 < 2)) false


private def normalBinary32 (m e : Nat) : Nat :=
  e * 8388608 + (m - 8388608)

private theorem binary32_positive_normal_parts (m e : Nat)
    (normal : 8388608 ≤ m ∧ m < 16777216)
    (expRange : 1 ≤ e ∧ e ≤ 254) :
    let x := normalBinary32 m e
    Kikizake.Float.sign ⟨23,8⟩ x = false ∧ Kikizake.Float.isNaN ⟨23,8⟩ x = false ∧
      Kikizake.Float.isInf ⟨23,8⟩ x = false ∧ Kikizake.Float.sig ⟨23,8⟩ x = m ∧
      Kikizake.Float.ex ⟨23,8⟩ x = (e : Int) - 150 := by
  let x := normalBinary32 m e
  have small : m - 8388608 < 8388608 := by omega
  have expField : Kikizake.Float.expField ⟨23,8⟩ x = e := by
    unfold Kikizake.Float.expField
    rw [Nat.shiftRight_eq_div_pow]
    change (e * 8388608 + (m - 8388608)) / 8388608 % 256 = _
    rw [Nat.mul_comm e, Nat.mul_add_div (by decide : 0 < 8388608), Nat.div_eq_of_lt small,
      Nat.add_zero, Nat.mod_eq_of_lt (by omega : e < 256)]
  have fraction : Kikizake.Float.frac ⟨23,8⟩ x = m - 8388608 := by
    change (e * 8388608 + (m - 8388608)) % 8388608 = _
    rw [Nat.mul_add_mod_self_right, Nat.mod_eq_of_lt small]
  have sign : Kikizake.Float.sign ⟨23,8⟩ x = false := by
    unfold Kikizake.Float.sign
    rw [Nat.shiftRight_eq_div_pow]
    have top : x < 2147483648 := by dsimp [x, normalBinary32]; omega
    change (x / 2147483648 % 2 == 1) = false
    rw [Nat.div_eq_of_lt top]
    rfl
  change Kikizake.Float.sign ⟨23,8⟩ x = false ∧ Kikizake.Float.isNaN ⟨23,8⟩ x = false ∧
    Kikizake.Float.isInf ⟨23,8⟩ x = false ∧ Kikizake.Float.sig ⟨23,8⟩ x = m ∧
    Kikizake.Float.ex ⟨23,8⟩ x = (e : Int) - 150
  simp [sign, Kikizake.Float.isNaN, Kikizake.Float.isInf, Kikizake.Float.sig, Kikizake.Float.ex,
    Kikizake.Float.bias, expField, fraction, show e ≠ 0 by omega]
  omega

/-- The binary32 row displacement agrees with widening the inputs, computing
the exact binary64 product, and rounding that product once to binary32. -/
theorem ramp_product_rounds_once (m n em en : Nat)
    (mNormal : 8388608 ≤ m ∧ m < 16777216)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (mRange : 1 ≤ em ∧ em ≤ 254)
    (nRange : 1 ≤ en ∧ en ≤ 254)
    (exponentBound : em + en ≤ 300) :
    narrowPositiveBinary64 (widenedRampProduct m n em en) =
      Kikizake.Float.mul ⟨23,8⟩ (normalBinary32 m em) (normalBinary32 n en) := by
  let k := 300 - (em + en)
  have pos : 0 < m * n := Nat.mul_pos (by omega) (by omega)
  have fit : m * n < 2 ^ 53 := by
    calc
      m * n ≤ 16777216 * 16777216 := Nat.mul_le_mul (by omega) (by omega)
      _ < 2 ^ 53 := by decide
  have scale : k ≤ 1022 := by dsimp [k]; omega
  have exactWord : widenedRampProduct m n em en =
      Kikizake.Float.round ⟨52,11⟩ false (m * n) (2 ^ k) := by
    let product := m * n
    let field := ((product.log2 : Int) - k + 1023).toNat
    have wide : widenedRampProduct m n em en =
        field * 4503599627370496 + (product * 2 ^ (52 - product.log2) - 4503599627370496) :=
      widened_ramp_product_is_exact _ _ _ _ mNormal nNormal mRange nRange exponentBound
    have dyadic : Kikizake.Float.round ⟨52,11⟩ false product (2 ^ k) =
        field * 4503599627370496 + (product * 2 ^ (52 - product.log2) - 4503599627370496) :=
      dyadic_round_binary64_exact _ _ pos fit scale
    exact wide.trans dyadic.symm
  calc
    narrowPositiveBinary64 (widenedRampProduct m n em en) =
        narrowPositiveBinary64 (Kikizake.Float.round ⟨52,11⟩ false (m * n) (2 ^ k)) :=
      congrArg narrowPositiveBinary64 exactWord
    _ = Kikizake.Float.round ⟨23,8⟩ false (m * n) (2 ^ k) :=
      narrow_rounded_dyadic_binary64 _ _ pos fit scale
    _ = _ := ?_
  clear exactWord
  obtain ⟨mSign, mNaN, mInf, mSig, mExp⟩ := binary32_positive_normal_parts _ _ mNormal mRange
  obtain ⟨nSign, nNaN, nInf, nSig, nExp⟩ := binary32_positive_normal_parts _ _ nNormal nRange
  have shift : (em : Int) - 150 + ((en : Int) - 150) = -(k : Int) := by dsimp [k]; omega
  rw [finite_mul_uses_exact_product _ _ _ mNaN nNaN mInf nInf, mSign, nSign, mSig, nSig, mExp, nExp, shift]
  by_cases zero : k = 0
  · simp [Kikizake.Float.pow2, zero]
  · have neg : ¬ 0 ≤ -(k : Int) := by omega
    have exponent : (-(-(k : Int))).toNat = k := by omega
    simp only [show (false != false) = false by decide, Kikizake.Float.pow2, neg, ite_false,
      exponent, Nat.mul_one]

/-- The sign is attached independently of the rounded magnitude. -/
private theorem round_attach_sign (F : Kikizake.Float.Fmt) (sign : Bool) (a b : Nat) :
    Kikizake.Float.round F sign a b =
      (if sign then Kikizake.Float.sbit F else 0) + Kikizake.Float.round F false a b := by
  let d : Int := (a.log2 : Int) - (b.log2 : Int)
  let l := if a * (Kikizake.Float.pow2 d).2 < b * (Kikizake.Float.pow2 d).1 then d-1 else d
  let q : Int := max (l-F.m) (Kikizake.Float.emin F)
  let inputs := if q ≥ 0 then (a,b * 2 ^ q.toNat) else (a * 2 ^ (-q).toNat,b)
  let raw := gridRoundEven inputs.1 inputs.2
  let rounded := if raw = 2 ^ (F.m + 1) then (2 ^ F.m, q + 1) else (raw,q)
  let sb := if sign then Kikizake.Float.sbit F else 0
  unfold Kikizake.Float.round
  simp only [Bool.false_eq_true, ite_false, Nat.zero_add]
  change (if a = 0 then sb else
      if rounded.2 + F.m > (Kikizake.Float.bias F : Int) then sb + Kikizake.Float.inf F
      else if rounded.1 < 2 ^ F.m then sb + rounded.1
      else sb + (rounded.2 + Kikizake.Float.bias F + F.m).toNat * 2 ^ F.m + (rounded.1 - 2 ^ F.m)) =
    sb + (if a = 0 then 0 else
      if rounded.2 + F.m > (Kikizake.Float.bias F : Int) then Kikizake.Float.inf F
      else if rounded.1 < 2 ^ F.m then rounded.1
      else (rounded.2 + Kikizake.Float.bias F + F.m).toNat * 2 ^ F.m + (rounded.1 - 2 ^ F.m))
  split
  · simp
  · split
    · rfl
    · split
      · rfl
      · exact Nat.add_assoc _ _ _


private def attachFloatSign (F : Kikizake.Float.Fmt) (sign : Bool) (x : Nat) : Nat :=
  (if sign then Kikizake.Float.sbit F else 0) + x

private theorem attach_float_sign_fields (F : Kikizake.Float.Fmt) (x : Nat) (s : Bool)
    (fit : x < Kikizake.Float.sbit F) :
    let y := attachFloatSign F s x
    Kikizake.Float.sign F y = s ∧ Kikizake.Float.expField F y = Kikizake.Float.expField F x ∧
      Kikizake.Float.frac F y = Kikizake.Float.frac F x := by
  let high := Kikizake.Float.sbit F
  have highPos : 0 < high := Nat.pow_pos (by decide)
  have divHigh : x / high = 0 := Nat.div_eq_of_lt fit
  have top : (high + x) / high = 1 := by
    calc
      (high + x) / high = (high * 1 + x) / high := by rw [Nat.mul_one]
      _ = 1 := by rw [Nat.mul_add_div highPos, divHigh, Nat.add_zero]
  cases s
  · simp [attachFloatSign, Kikizake.Float.sign, Nat.shiftRight_eq_div_pow, divHigh, ← show high = 2 ^ (F.w+F.m) by rfl]
  · have splitHigh : high = 2 ^ F.m * 2 ^ F.w := by
      unfold high Kikizake.Float.sbit
      rw [Nat.add_comm, Nat.pow_add]
    have positive : 0 < 2 ^ F.m := Nat.pow_pos (by decide)
    have exponent : (high + x) / 2 ^ F.m % 2 ^ F.w = x / 2 ^ F.m % 2 ^ F.w := by
      rw [splitHigh, Nat.mul_add_div positive, Nat.add_comm, Nat.add_mod_right]
    have fraction : (high + x) % 2 ^ F.m = x % 2 ^ F.m := by
      rw [splitHigh, Nat.mul_comm (2 ^ F.m), Nat.mul_add_mod_self_right]
    simp only [attachFloatSign, ite_true, Kikizake.Float.sign,
      Kikizake.Float.expField, Kikizake.Float.frac, Nat.shiftRight_eq_div_pow]
    change ((high + x) / high % 2 == 1) = true ∧
      (high + x) / 2 ^ F.m % 2 ^ F.w = x / 2 ^ F.m % 2 ^ F.w ∧
      (high + x) % 2 ^ F.m = x % 2 ^ F.m
    rw [top, exponent, fraction]
    simp

private theorem finite_multiply_with_signs (F : Kikizake.Float.Fmt) (x y : Nat) (sx sy : Bool)
    (xFits : x < Kikizake.Float.sbit F) (yFits : y < Kikizake.Float.sbit F)
    (xNaN : Kikizake.Float.isNaN F x = false) (yNaN : Kikizake.Float.isNaN F y = false)
    (xInf : Kikizake.Float.isInf F x = false) (yInf : Kikizake.Float.isInf F y = false) :
    Kikizake.Float.mul F (attachFloatSign F sx x) (attachFloatSign F sy y) =
      attachFloatSign F (sx != sy) (Kikizake.Float.mul F x y) := by
  obtain ⟨xSign,xField,xFrac⟩ := attach_float_sign_fields F x sx xFits
  obtain ⟨ySign,yField,yFrac⟩ := attach_float_sign_fields F y sy yFits
  obtain ⟨xPositive,_,_⟩ := attach_float_sign_fields F x false xFits
  obtain ⟨yPositive,_,_⟩ := attach_float_sign_fields F y false yFits
  have posX : Kikizake.Float.sign F x = false := by simpa [attachFloatSign] using xPositive
  have posY : Kikizake.Float.sign F y = false := by simpa [attachFloatSign] using yPositive
  have sxNaN : Kikizake.Float.isNaN F (attachFloatSign F sx x) = false := by
    simpa only [Kikizake.Float.isNaN, xField, xFrac] using xNaN
  have syNaN : Kikizake.Float.isNaN F (attachFloatSign F sy y) = false := by
    simpa only [Kikizake.Float.isNaN, yField, yFrac] using yNaN
  have sxInf : Kikizake.Float.isInf F (attachFloatSign F sx x) = false := by
    simpa only [Kikizake.Float.isInf, xField, xFrac] using xInf
  have syInf : Kikizake.Float.isInf F (attachFloatSign F sy y) = false := by
    simpa only [Kikizake.Float.isInf, yField, yFrac] using yInf
  rw [finite_mul_uses_exact_product _ _ _ sxNaN syNaN sxInf syInf,
    finite_mul_uses_exact_product _ _ _ xNaN yNaN xInf yInf, xSign, ySign, posX, posY]
  simp only [Kikizake.Float.sig, Kikizake.Float.ex, xField, yField, xFrac, yFrac,
    show (false != false) = false by decide, round_attach_sign _ (sx != sy)]
  rfl


private def narrowFiniteBinary64 (x : Nat) : Nat :=
  let F : Kikizake.Float.Fmt := ⟨52,11⟩
  let s := Kikizake.Float.pow2 (Kikizake.Float.ex F x)
  Kikizake.Float.round ⟨23,8⟩ (Kikizake.Float.sign F x) (Kikizake.Float.sig F x * s.1) s.2

private theorem narrowing_attaches_sign (x : Nat) (s : Bool)
    (fit : x < Kikizake.Float.sbit ⟨52,11⟩) :
    narrowFiniteBinary64 (attachFloatSign ⟨52,11⟩ s x) =
      attachFloatSign ⟨23,8⟩ s (narrowPositiveBinary64 x) := by
  obtain ⟨sign,field,frac⟩ := attach_float_sign_fields _ _ _ fit
  unfold narrowFiniteBinary64 narrowPositiveBinary64
  dsimp only
  rw [sign]
  simp only [Kikizake.Float.ex, Kikizake.Float.sig, field, frac, round_attach_sign _ s]
  rfl

private def signedWidenedRampProduct (m n em en : Nat) (sm sn : Bool) : Nat :=
  Kikizake.Float.mul ⟨52,11⟩
    (attachFloatSign ⟨52,11⟩ sm (widenNormalToBinary64 m em))
    (attachFloatSign ⟨52,11⟩ sn (widenNormalToBinary64 n en))

/-- For either sign of each normal binary32 operand, one binary32 rounding
of the exact widened product agrees with computing the product in binary32. -/
theorem signed_ramp_product_rounds_once (m n em en : Nat) (sm sn : Bool)
    (mNormal : 8388608 ≤ m ∧ m < 16777216)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (mRange : 1 ≤ em ∧ em ≤ 254)
    (nRange : 1 ≤ en ∧ en ≤ 254)
    (exponentBound : em + en ≤ 300) :
    narrowFiniteBinary64 (signedWidenedRampProduct m n em en sm sn) =
      Kikizake.Float.mul ⟨23,8⟩
        (attachFloatSign ⟨23,8⟩ sm (normalBinary32 m em))
        (attachFloatSign ⟨23,8⟩ sn (normalBinary32 n en)) := by
  obtain ⟨_,mNaN,mInf,_,_⟩ := widened_normal_significand_and_exponent _ _ mNormal mRange
  obtain ⟨_,nNaN,nInf,_,_⟩ := widened_normal_significand_and_exponent _ _ nNormal nRange
  have mFit : widenNormalToBinary64 m em < Kikizake.Float.sbit ⟨52,11⟩ := by
    change (em + 896) * 4503599627370496 + (m - 8388608) * 536870912 < 9223372036854775808
    omega
  have nFit : widenNormalToBinary64 n en < Kikizake.Float.sbit ⟨52,11⟩ := by
    change (en + 896) * 4503599627370496 + (n - 8388608) * 536870912 < 9223372036854775808
    omega
  have mBitsFit : normalBinary32 m em < Kikizake.Float.sbit ⟨23,8⟩ := by
    change em * 8388608 + (m - 8388608) < 2147483648
    omega
  have nBitsFit : normalBinary32 n en < Kikizake.Float.sbit ⟨23,8⟩ := by
    change en * 8388608 + (n - 8388608) < 2147483648
    omega
  let p := m * n
  have pFit : p < 2 ^ 53 := by
    calc
      p ≤ 16777216 * 16777216 := Nat.mul_le_mul (by omega) (by omega)
      _ < 2 ^ 53 := by decide
  obtain ⟨pLog, _, pNorm⟩ := normalized_dyadic_significand p (Nat.mul_pos (by omega) (by omega)) pFit
  let e := ((p.log2 : Int) - (300 - (em + en) : Nat) + 1023).toNat
  have eFit : e ≤ 1075 := by dsimp [e]; omega
  have productFit : widenedRampProduct m n em en < Kikizake.Float.sbit ⟨52,11⟩ := by
    have exactWord :
        widenedRampProduct m n em en = e * 4503599627370496 + (p * 2 ^ (52 - p.log2) - 4503599627370496) :=
      widened_ramp_product_is_exact _ _ _ _ mNormal nNormal mRange nRange exponentBound
    rw [exactWord]
    change e * 4503599627370496 + (p * 2 ^ (52 - p.log2) - 4503599627370496) < 9223372036854775808
    change p * 2 ^ (52 - p.log2) < 9007199254740992 at pNorm
    omega
  obtain ⟨_,m32NaN,m32Inf,_,_⟩ := binary32_positive_normal_parts _ _ mNormal mRange
  obtain ⟨_,n32NaN,n32Inf,_,_⟩ := binary32_positive_normal_parts _ _ nNormal nRange
  unfold signedWidenedRampProduct
  rw [finite_multiply_with_signs _ _ _ _ _ mFit nFit mNaN nNaN mInf nInf,
    finite_multiply_with_signs _ _ _ _ _ mBitsFit nBitsFit m32NaN n32NaN m32Inf n32Inf]
  change narrowFiniteBinary64 (attachFloatSign ⟨52,11⟩ (sm != sn) (widenedRampProduct m n em en)) = _
  rw [narrowing_attaches_sign _ _ productFit,
    ramp_product_rounds_once _ _ _ _ mNormal nNormal mRange nRange exponentBound]

/-- Multiplying by an offset between zero and the full positive height
respects any upper bound already proved on the full displacement. -/
private theorem partial_displacement_bound (slope off offDen height upper : Nat)
    (withinEdge : off ≤ height * offDen)
    (fullBound : height * slope ≤ upper) :
    off * slope ≤ upper * offDen := by
  calc
    off * slope ≤ (height * offDen) * slope := Nat.mul_le_mul_right _ withinEdge
    _ = (height * slope) * offDen := by rw [Nat.mul_right_comm]
    _ ≤ upper * offDen := Nat.mul_le_mul_right _ fullBound

/-- In coarse numerator units, a chopped positive quotient times any
nonnegative partial row offset stays below the original displacement. -/
theorem chopped_ramp_partial_product_bound (n d off offDen : Nat)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (withinEdge : off ≤ d * offDen) :
    off * (coarseRatioNumerator n d / d) ≤ coarseRatioNumerator n d * offDen :=
  partial_displacement_bound _ _ _ _ _ withinEdge
    (choppedQuotientProductInterval _ _ (by omega)).1

/-- Round-to-nearest division admits at most half a divisor of extra
displacement, in the same exact units, before the final product rounds. -/
private theorem nearest_ramp_partial_product_bound (n d off offDen : Nat)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (withinEdge : off ≤ d * offDen) :
    off * gridRoundEven (coarseRatioNumerator n d) d ≤
      (coarseRatioNumerator n d + d / 2) * offDen := by
  let numerator := coarseRatioNumerator n d
  have dPos : 0 < d := by omega
  have fullBound : d * gridRoundEven numerator d ≤ numerator + d / 2 := by
    have quotient := Nat.mod_add_div numerator d
    have remainder := Nat.mod_lt numerator dPos
    unfold gridRoundEven
    dsimp
    split
    · simp only [Nat.mul_add, Nat.mul_one]
      omega
    · omega
  exact partial_displacement_bound _ _ _ _ _ withinEdge fullBound


/-- When the original displacement is at most 256 pixels, the extra
positive displacement in exact units is at most 2^-16 pixels. -/
theorem nearest_partial_displacement_pixel_slack (n d off offDen unitsPerPixel : Nat)
    (nNormal : 8388608 ≤ n ∧ n < 16777216)
    (dNormal : 8388608 ≤ d ∧ d < 16777216)
    (withinEdge : off ≤ d * offDen)
    (withinViewport : coarseRatioNumerator n d ≤ 256 * unitsPerPixel) :
    off * gridRoundEven (coarseRatioNumerator n d) d * 65536 ≤
      (coarseRatioNumerator n d * 65536 + unitsPerPixel) * offDen := by
  let a := coarseRatioNumerator n d
  have dPos : 0 < d := by omega
  have qLower := (coarseRatioSignificandRange _ _ nNormal dNormal).1
  have numeratorLower : d * 8388608 ≤ a := by
    rw [Nat.mul_comm]
    exact (Nat.le_div_iff_mul_le dPos).1 qLower
  have halfBound : d / 2 * 65536 ≤ unitsPerPixel := by
    apply (Nat.mul_le_mul_right_iff (by decide : 0 < 256)).1
    calc
      d / 2 * 65536 * 256 = (d / 2 * 2) * 8388608 := by simp only [Nat.mul_assoc]
      _ ≤ d * 8388608 := Nat.mul_le_mul_right _ (by omega)
      _ ≤ a := numeratorLower
      _ ≤ unitsPerPixel * 256 := by rw [Nat.mul_comm]; exact withinViewport
  have wholeBound : (a + d / 2) * 65536 ≤ a * 65536 + unitsPerPixel := by
    rw [Nat.add_mul]
    exact Nat.add_le_add_left halfBound _
  calc
    off * gridRoundEven (coarseRatioNumerator n d) d * 65536
        ≤ ((a + d / 2) * offDen) * 65536 :=
      Nat.mul_le_mul_right _ (nearest_ramp_partial_product_bound _ _ _ _ dNormal withinEdge)
    _ = ((a + d / 2) * 65536) * offDen := by rw [Nat.mul_right_comm]
    _ ≤ (a * 65536 + unitsPerPixel) * offDen := Nat.mul_le_mul_right _ wholeBound

/-- Encode a rounded positive significand on the binary32 grid. Carry into
the next exponent when the significand rounds to exactly twice its base. -/
private def packNormalQuotient (raw : Nat) (field : Int) : Nat :=
  if raw = 16777216 then normalBinary32 8388608 (field + 1).toNat
  else normalBinary32 raw field.toNat

private theorem normal_ratio_rounded_grid_range (n d : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216) :
    8388608 ≤ gridRoundEven (coarseRatioNumerator n d) d ∧
      gridRoundEven (coarseRatioNumerator n d) d ≤ 16777216 := by
  have q := coarseRatioSignificandRange _ _ hn hd
  unfold gridRoundEven
  dsimp
  split <;> omega

/-- Rounding a scaled positive ratio of binary32 significands uses the
derived integer grid, with no subnormal result or exponent overflow. -/
private theorem scaled_ratio_rounded_binary32 (n d ns ds : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (fieldRange : 1 ≤ (ns : Int) - (ds : Int) + (if d ≤ n then 127 else 126) ∧
      (ns : Int) - (ds : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    Kikizake.Float.round ⟨23,8⟩ false (n * 2 ^ ns) (d * 2 ^ ds) =
      packNormalQuotient (gridRoundEven (coarseRatioNumerator n d) d)
        ((ns : Int) - (ds : Int) + (if d ≤ n then 127 else 126)) := by
  let a := n * 2 ^ ns
  let b := d * 2 ^ ds
  let delta : Int := (ns : Int) - (ds : Int)
  let k : Nat := if d ≤ n then 23 else 24
  let e : Int := delta - (k : Int)
  let raw := gridRoundEven (coarseRatioNumerator n d) d
  have aPos : 0 < a := Nat.mul_pos (by omega) (Nat.pow_pos (by decide))
  have dPos : 0 < d := by omega
  have logN : n.log2 = 23 := (Nat.log2_eq_iff (by omega : n ≠ 0)).2 hn
  have logD : d.log2 = 23 := (Nat.log2_eq_iff (by omega : d ≠ 0)).2 hd
  have logs : (a.log2 : Int) - (b.log2 : Int) = delta := by
    dsimp [a,b,delta]
    rw [log2_mul_power_of_two _ _ (by omega), log2_mul_power_of_two _ _ dPos, logN, logD]
    omega
  have normalized :
      (if a * (Kikizake.Float.pow2 delta).2 < b * (Kikizake.Float.pow2 delta).1
        then delta - 1 else delta) - 23 = e := by
    have cmp : a * (Kikizake.Float.pow2 delta).2 < b * (Kikizake.Float.pow2 delta).1 ↔ n < d :=
      scaled_ratio_normalization_comparison n d ns ds
    simp only [cmp]
    dsimp [e,k]
    by_cases h : d ≤ n
    · simp [h, show ¬ n < d by omega]
    · simp [h, show n < d by omega]
      omega
  have field : e + 127 + 23 = delta + (if d ≤ n then 127 else 126) := by
    dsimp [e,k]
    split <;> omega
  have range : 1 ≤ e + 127 + 23 ∧ e + 127 + 23 ≤ 253 := by
    rw [field]
    exact fieldRange
  have emin : max e (Kikizake.Float.emin ⟨23,8⟩) = e := by
    apply Int.max_eq_left
    change -149 ≤ e
    omega
  have coarse : coarseRatioNumerator n d = n * 2 ^ k := by
    dsimp [coarseRatioNumerator,k]
    split <;> rfl
  have grid : (let pair := if 0 ≤ e then (a,b * 2 ^ e.toNat) else (a * 2 ^ (-e).toNat,b)
      gridRoundEven pair.1 pair.2) = raw := by
    dsimp [e,a,b,delta,raw]
    rw [coarse]
    exact grid_round_on_scaled_ratio n d ns ds k
  have rawRange : 8388608 ≤ raw ∧ raw ≤ 16777216 := normal_ratio_rounded_grid_range _ _ hn hd
  change Kikizake.Float.round ⟨23,8⟩ false a b = packNormalQuotient raw _
  unfold Kikizake.Float.round
  simp only [Bool.false_eq_true, ite_false, Nat.zero_add, Nat.ne_of_gt aPos, logs,
    show ((23 : Nat) : Int) = 23 by rfl, normalized, emin]
  let encode (quotient : Nat) :=
    let (m,exp) := if quotient = 16777216 then (8388608,e+1) else (quotient,e)
    if exp + 23 > 127 then Kikizake.Float.inf ⟨23,8⟩
    else if m < 8388608 then m
    else (exp + 127 + 23).toNat * 8388608 + (m - 8388608)
  calc
    _ = encode raw := congrArg encode grid
    _ = packNormalQuotient raw (delta + (if d ≤ n then 127 else 126)) := ?_
  rw [← field]
  unfold encode
  unfold packNormalQuotient normalBinary32
  by_cases carry : raw = 16777216
  · simp only [carry, ite_true, show ¬ (e + 1) + 23 > 127 by omega, show ¬ (8388608 : Nat) < 8388608 by decide,
      ite_false, show e + 1 + 127 + 23 = e + 127 + 23 + 1 by omega]
  · simp only [carry, ite_false, show ¬ e + 23 > 127 by omega, Nat.not_lt.mpr rawRange.1]


private def normalSseQuotient (n d ne de : Nat) : Nat :=
  Kikizake.Float.div ⟨23,8⟩ (normalBinary32 n ne) (normalBinary32 d de)

/-- The positive normal SSE quotient encodes the same rounded significand
used in the exact partial-displacement bound. -/
theorem normal_sse_quotient_matches_displacement_grid (n d ne de : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    normalSseQuotient n d ne de =
      packNormalQuotient (gridRoundEven (coarseRatioNumerator n d) d)
        ((ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)) := by
  obtain ⟨nSign,nNaN,nInf,nSig,nExp⟩ := binary32_positive_normal_parts n ne hn hne
  obtain ⟨dSign,dNaN,dInf,dSig,dExp⟩ := binary32_positive_normal_parts d de hd hde
  have nonzero : Kikizake.Float.sig ⟨23,8⟩ (normalBinary32 d de) ≠ 0 := by
    rw [dSig]
    omega
  have delta : (ne : Int) - 150 - ((de : Int) - 150) = (ne : Int) - (de : Int) := by omega
  unfold normalSseQuotient
  rw [finite_nonzero_div_uses_exact_ratio _ _ _ nNaN dNaN nInf dInf nonzero,
    nSign,dSign,nSig,dSig,nExp,dExp,delta]
  by_cases h : de ≤ ne
  · have pos : 0 ≤ (ne : Int) - de := by omega
    have shift : ((ne - de : Nat) : Int) - (0 : Int) = (ne : Int) - de := by omega
    simp only [show (false != false) = false by decide, Kikizake.Float.pow2, pos, ite_true,
      Int.toNat_sub, Nat.mul_one]
    have fit : 1 ≤ ((ne-de : Nat) : Int) - (0 : Int) + (if d ≤ n then 127 else 126) ∧
        ((ne-de : Nat) : Int) - (0 : Int) + (if d ≤ n then 127 else 126) ≤ 253 := by
      rw [shift]; exact fieldRange
    have outcome := scaled_ratio_rounded_binary32 n d (ne-de) 0 hn hd fit
    simpa only [Int.natCast_zero, shift, Nat.pow_zero, Nat.mul_one] using outcome
  · have neg : ¬ 0 ≤ (ne : Int) - de := by omega
    have rev : -((ne : Int) - de) = (de : Int) - ne := by omega
    have shift : (0 : Int) - ((de - ne : Nat) : Int) = (ne : Int) - de := by omega
    simp only [show (false != false) = false by decide, Kikizake.Float.pow2, neg, ite_false,
      rev, Int.toNat_sub, Nat.mul_one]
    have fit : 1 ≤ (0 : Int) - ((de-ne : Nat) : Int) + (if d ≤ n then 127 else 126) ∧
        (0 : Int) - ((de-ne : Nat) : Int) + (if d ≤ n then 127 else 126) ≤ 253 := by
      rw [shift]; exact fieldRange
    have outcome := scaled_ratio_rounded_binary32 n d 0 (de-ne) hn hd fit
    simpa only [Int.natCast_zero, shift, Nat.pow_zero, Nat.mul_one] using outcome


private def hasCoarseBinary32Value (bits : Nat) (base : Int) (raw : Nat) : Prop :=
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  Kikizake.Float.sign F bits = false ∧ base ≤ Kikizake.Float.ex F bits ∧
    Kikizake.Float.sig F bits * 2 ^ (Kikizake.Float.ex F bits - base).toNat = raw

private theorem packed_normal_quotient_exact_grid (raw : Nat) (field : Int)
    (fitField : 1 ≤ field ∧ field ≤ 253)
    (fitRaw : 8388608 ≤ raw ∧ raw ≤ 16777216) :
    hasCoarseBinary32Value (packNormalQuotient raw field) (field - 150) raw := by
  unfold hasCoarseBinary32Value
  dsimp only
  by_cases carry : raw = 16777216
  · let next := (field + 1).toNat
    have nextRange : 1 ≤ next ∧ next ≤ 254 := by dsimp [next]; omega
    have word : packNormalQuotient raw field = normalBinary32 8388608 next := by
      unfold packNormalQuotient
      rw [ite_eq_left carry]
    obtain ⟨sign,_,_,sig,ex⟩ := binary32_positive_normal_parts 8388608 next (by decide) nextRange
    rw [word, sign, sig, ex]
    have step : (next : Int) - 150 - (field - 150) = 1 := by dsimp [next]; omega
    rw [step, carry]
    constructor
    · rfl
    · exact ⟨by dsimp [next]; omega, rfl⟩
  · have fieldRange : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
    have word : packNormalQuotient raw field = normalBinary32 raw field.toNat := by
      unfold packNormalQuotient
      rw [ite_eq_right carry]
    obtain ⟨sign,_,_,sig,ex⟩ := binary32_positive_normal_parts raw field.toNat
      ⟨fitRaw.1, by omega⟩ fieldRange
    rw [word,sign,sig,ex,Int.toNat_of_nonneg (by omega : 0 ≤ field),Int.sub_self]
    exact ⟨rfl, Int.le_refl _, by simp⟩

/-- Decode the computed SSE slope in units of the coarse quotient grid.
An exponent carry still represents the same rounded integer grid point. -/
theorem normal_sse_quotient_has_exact_grid_value (n d ne de : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
    let raw := gridRoundEven (coarseRatioNumerator n d) d
    hasCoarseBinary32Value (normalSseQuotient n d ne de) (field - 150) raw := by
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let raw := gridRoundEven (coarseRatioNumerator n d) d
  have bits : normalSseQuotient n d ne de = packNormalQuotient raw field :=
    normal_sse_quotient_matches_displacement_grid _ _ _ _ hn hd hne hde fieldRange
  exact (congrArg (fun word => hasCoarseBinary32Value word (field - 150) raw) bits).mpr
    (packed_normal_quotient_exact_grid _ _ fieldRange (normal_ratio_rounded_grid_range _ _ hn hd))

/-- The actual normal SSE quotient obeys the positive-row displacement bound
after decoding its significand in the normalized quotient units. -/
theorem normal_sse_partial_displacement_within_pixel_slack (n d ne de off offDen unitsPerPixel : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253)
    (withinEdge : off ≤ d * offDen)
    (withinViewport : coarseRatioNumerator n d ≤ 256 * unitsPerPixel) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let bits := normalSseQuotient n d ne de
    let base := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) - 150
    off * (Kikizake.Float.sig F bits * 2 ^ (Kikizake.Float.ex F bits - base).toNat) * 65536 ≤
      (coarseRatioNumerator n d * 65536 + unitsPerPixel) * offDen := by
  have grid := normal_sse_quotient_has_exact_grid_value n d ne de hn hd hne hde fieldRange
  exact (congrArg (fun value =>
    off * value * 65536 ≤ (coarseRatioNumerator n d * 65536 + unitsPerPixel) * offDen) grid.2.2).mpr
      (nearest_partial_displacement_pixel_slack _ _ _ _ _ hn hd withinEdge withinViewport)

/-- The normal x87 quotient has the chopped significand at the unchanged
coarse exponent. Express it as the corresponding normal binary32 word. -/
private theorem normal_x87_word_on_coarse_grid (n d ne de : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
    scaledX87Division n d ne de = normalBinary32 (coarseRatioNumerator n d / d) field.toNat := by
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  have fitField : 1 ≤ field ∧ field ≤ 253 := fieldRange
  have bias : (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) = field + 896 := by
    dsimp only [field]
    split <;> omega
  have limit : 897 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) < 1151 := by rw [bias]; omega
  have packed := scaled_x87_division_truncates _ _ _ _ hn hd hne hde limit
  have biased : (field + 896).toNat - 896 = field.toNat := by omega
  have decodeField :=
    (congrArg (fun e : Int => e.toNat - 896) bias).trans biased
  exact packed.trans
    (congrArg (fun e : Nat => e * 8388608 + (coarseRatioNumerator n d / d - 8388608)) decodeField)

/-- The normal chopped quotient represents its integer significand exactly
in the same coarse quotient units used for nearest-even division. -/
private theorem normal_x87_quotient_has_exact_grid_value (n d ne de : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
    hasCoarseBinary32Value (scaledX87Division n d ne de) (field - 150)
      (coarseRatioNumerator n d / d) := by
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let raw := coarseRatioNumerator n d / d
  have fitField : 1 ≤ field ∧ field ≤ 253 := fieldRange
  have fitRaw : 8388608 ≤ raw ∧ raw < 16777216 := coarseRatioSignificandRange _ _ hn hd
  have scaled : scaledX87Division n d ne de = normalBinary32 raw field.toNat :=
    normal_x87_word_on_coarse_grid n d ne de hn hd hne hde fieldRange
  have word : normalBinary32 raw field.toNat = packNormalQuotient raw field := by
    unfold packNormalQuotient
    rw [ite_eq_right (by omega : raw ≠ 16777216)]
  exact (congrArg (fun bits => hasCoarseBinary32Value bits (field - 150) raw)
    (scaled.trans word)).mpr
      (packed_normal_quotient_exact_grid _ _ fieldRange ⟨fitRaw.1, Nat.le_of_lt fitRaw.2⟩)

/-- The normal x87 quotient in the actual model cannot overshoot the full
displacement, before the binary32 multiplication rounds the partial result. -/
theorem normal_x87_partial_displacement_does_not_overshoot (n d ne de off offDen : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253)
    (withinEdge : off ≤ d * offDen) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let bits := scaledX87Division n d ne de
    let base := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) - 150
    off * (Kikizake.Float.sig F bits * 2 ^ (Kikizake.Float.ex F bits - base).toNat) ≤
      coarseRatioNumerator n d * offDen := by
  have grid := normal_x87_quotient_has_exact_grid_value n d ne de hn hd hne hde fieldRange
  exact (congrArg (fun value => off * value ≤ coarseRatioNumerator n d * offDen) grid.2.2).mpr
    (chopped_ramp_partial_product_bound _ _ _ _ hd withinEdge)

/-- Map a normal offset no larger than its height to the integral units
of the height significand. Field order is checked on actual f32 words. -/
private theorem normal_offset_in_height_units (o d oe de : Nat)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (exponentOrder : oe ≤ de)
    (sameExponent : oe = de → o ≤ d) :
    o ≤ d * 2 ^ (de - oe) := by
  by_cases same : oe = de
  · rw [same, Nat.sub_self, Nat.pow_zero, Nat.mul_one]
    exact sameExponent same
  · have powLower : 2 ≤ 2 ^ (de - oe) := by
      change 2 ^ 1 ≤ 2 ^ (de - oe)
      apply Nat.pow_le_pow_right (by decide)
      omega
    calc
      o ≤ d * 2 := by omega
      _ ≤ d * 2 ^ (de - oe) := Nat.mul_le_mul_left _ powLower

private theorem viewport_delta_in_significand_units (n ne : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (fieldBound : ne ≤ 135)
    (atLimit : ne = 135 → n = 8388608) :
    n ≤ 256 * 2 ^ (150 - ne) := by
  by_cases boundary : ne = 135
  · rw [atLimit boundary, boundary]
    decide
  · have base : 2 ^ 16 ≤ 2 ^ (150 - ne) := by
      apply Nat.pow_le_pow_right (by decide)
      omega
    calc
      n ≤ 256 * 2 ^ 16 := by omega
      _ ≤ 256 * 2 ^ (150 - ne) := Nat.mul_le_mul_left _ base

private def displacementPrecision (n d : Nat) : Nat := if d ≤ n then 23 else 24

private theorem viewport_delta_in_coarse_units (n d ne : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (fieldBound : ne ≤ 135)
    (atLimit : ne = 135 → n = 8388608) :
    coarseRatioNumerator n d ≤ 256 * 2 ^ ((150 - ne) + displacementPrecision n d) := by
  let p := displacementPrecision n d
  have scaling : coarseRatioNumerator n d = n * 2 ^ p := by
    dsimp [coarseRatioNumerator, p, displacementPrecision]
    split <;> rfl
  rw [scaling, Nat.pow_add, ← Nat.mul_assoc]
  exact Nat.mul_le_mul_right _ (viewport_delta_in_significand_units _ _ hn fieldBound atLimit)

/-- Connect the actual positive normal SSE quotient and offset fields to the
normalized fractional displacement bound for a viewport up to 256 pixels. -/
theorem normal_ramp_sse_projected_offset_bound (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 135)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (atLimit : ne = 135 → n = 8388608)
    (exponentOrder : oe ≤ de)
    (sameExponent : oe = de → o ≤ d)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let slope := normalSseQuotient n d ne de
    let base := (ne : Int) - (de : Int) - (displacementPrecision n d : Int)
    let offsetUnits := 2 ^ (de - oe)
    let pixelUnits := 2 ^ ((150 - ne) + displacementPrecision n d)
    o * (Kikizake.Float.sig F slope * 2 ^ (Kikizake.Float.ex F slope - base).toNat) * 65536 ≤
      (coarseRatioNumerator n d * 65536 + pixelUnits) * offsetUnits := by
  have base : (ne : Int) - (de : Int) - (displacementPrecision n d : Int) =
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) - 150 := by
    unfold displacementPrecision
    split <;> omega
  have bound := normal_sse_partial_displacement_within_pixel_slack n d ne de o
    (2 ^ (de - oe)) (2 ^ ((150 - ne) + displacementPrecision n d))
    hn hd ⟨hne.1, by omega⟩ hde fieldRange
    (normal_offset_in_height_units _ _ _ _ ho hd exponentOrder sameExponent)
    (viewport_delta_in_coarse_units _ _ _ hn hne.2 atLimit)
  dsimp only
  rw [base]
  exact bound


/-- Apply the chopped quotient bound to the actual normal binary32 offset
fields for an active positive Ramp row. -/
theorem normal_ramp_x87_projected_offset_bound (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (exponentOrder : oe ≤ de)
    (sameExponent : oe = de → o ≤ d)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let slope := scaledX87Division n d ne de
    let base := (ne : Int) - (de : Int) - (displacementPrecision n d : Int)
    o * (Kikizake.Float.sig F slope * 2 ^ (Kikizake.Float.ex F slope - base).toNat) ≤
      coarseRatioNumerator n d * 2 ^ (de - oe) := by
  have base : (ne : Int) - (de : Int) - (displacementPrecision n d : Int) =
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) - 150 := by
    unfold displacementPrecision
    split <;> omega
  have bound := normal_x87_partial_displacement_does_not_overshoot n d ne de o
    (2 ^ (de - oe)) hn hd hne hde fieldRange
    (normal_offset_in_height_units _ _ _ _ ho hd exponentOrder sameExponent)
  dsimp only
  rw [base]
  exact bound

private def positiveBinary32ProductRatio (x y : Nat) : Nat × Nat :=
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let scale := Kikizake.Float.pow2 (Kikizake.Float.ex F x + Kikizake.Float.ex F y)
  (Kikizake.Float.sig F x * Kikizake.Float.sig F y * scale.1, scale.2)

private def normalSsePartialExact (n d o ne de oe : Nat) : Nat × Nat :=
  positiveBinary32ProductRatio (normalSseQuotient n d ne de) (normalBinary32 o oe)

private theorem product_rational_bound_from_coarse_grid (slope offset n dxPower p offsetPower carry : Nat)
    (allowedCarry : carry ≤ dxPower + p + offsetPower)
    (bound : offset * (slope * 2 ^ carry) * 65536 ≤
      (n * 2 ^ p * 65536 + 2 ^ (dxPower + p)) * 2 ^ offsetPower) :
    slope * offset * 65536 * 2 ^ dxPower ≤
      (n * 65536 + 2 ^ dxPower) * 2 ^ (dxPower + p + offsetPower - carry) := by
  have unitScale : (n * 2 ^ p * 65536 + 2 ^ (dxPower + p)) * 2 ^ offsetPower =
      (n * 65536 + 2 ^ dxPower) * (2 ^ p * 2 ^ offsetPower) := by
    rw [Nat.pow_add, Nat.add_mul, Nat.add_mul]
    ac_rfl
  rw [unitScale] at bound
  have multiplied := Nat.mul_le_mul_right (2 ^ dxPower) bound
  have numeratorFactor :
      offset * (slope * 2 ^ carry) * 65536 * 2 ^ dxPower =
        (slope * offset * 65536 * 2 ^ dxPower) * 2 ^ carry := by ac_rfl
  have denominatorFactor :
      (n * 65536 + 2 ^ dxPower) * (2 ^ p * 2 ^ offsetPower) * 2 ^ dxPower =
      ((n * 65536 + 2 ^ dxPower) * 2 ^ (dxPower + p + offsetPower - carry)) * 2 ^ carry := by
    have factor : 2 ^ (dxPower + p + offsetPower - carry) * 2 ^ carry =
        2 ^ dxPower * (2 ^ p * 2 ^ offsetPower) := by
      rw [← Nat.pow_add, Nat.sub_add_cancel allowedCarry, Nat.pow_add, Nat.pow_add]
      ac_rfl
    rw [Nat.mul_assoc _ (2 ^ (dxPower + p + offsetPower - carry)), factor]
    ac_rfl
  rw [numeratorFactor, denominatorFactor] at multiplied
  exact Nat.le_of_mul_le_mul_right multiplied (Nat.pow_pos (by decide : 0 < 2))


private theorem packed_quotient_exponent_eq (raw : Nat) (field : Int)
    (h : 1 ≤ field ∧ field ≤ 253) (hr : 8388608 ≤ raw ∧ raw ≤ 16777216) :
    Kikizake.Float.ex ⟨23,8⟩ (packNormalQuotient raw field) =
      field - 150 + (if raw = 16777216 then 1 else 0) := by
  by_cases carry : raw = 16777216
  · have range : 1 ≤ (field + 1).toNat ∧ (field + 1).toNat ≤ 254 := by omega
    have parts := binary32_positive_normal_parts 8388608 (field + 1).toNat (by decide) range
    unfold packNormalQuotient
    rw [ite_eq_left carry, parts.2.2.2.2]
    simp only [carry, ite_true]
    omega
  · have range : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
    have parts := binary32_positive_normal_parts raw field.toNat ⟨hr.1, by omega⟩ range
    unfold packNormalQuotient
    rw [ite_eq_right carry, parts.2.2.2.2]
    simp only [carry, ite_false]
    omega


/-- A positive normal Ramp edge's actual SSE product is submitted to
binary32 rounding with an upper bound of the full horizontal displacement
plus 2^-16 pixels. -/
theorem normal_sse_projected_exact_product_bound (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 135)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (atLimit : ne = 135 → n = 8388608)
    (exponentOrder : oe ≤ de)
    (sameExponent : oe = de → o ≤ d)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let ratio := normalSsePartialExact n d o ne de oe
    let dxDen := 2 ^ (150 - ne)
    ratio.1 * 65536 * dxDen ≤ (n * 65536 + dxDen) * ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := normalSseQuotient n d ne de
  let p := displacementPrecision n d
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let dxPower := 150 - ne
  let offsetPower := de - oe
  let sharedPower := dxPower + p + offsetPower
  let raw := gridRoundEven (coarseRatioNumerator n d) d
  let carry : Nat := if raw = 16777216 then 1 else 0
  have nRange : 1 ≤ ne ∧ ne ≤ 254 := ⟨hne.1, by omega⟩
  have eqBits : slope = packNormalQuotient raw field :=
    normal_sse_quotient_matches_displacement_grid n d ne de hn hd nRange hde fieldRange
  have actualExp : Kikizake.Float.ex F slope = field - 150 + (carry : Int) := by
    have step : (carry : Int) = if raw = 16777216 then 1 else 0 := by
      dsimp only [carry]
      split <;> rfl
    have packed := packed_quotient_exponent_eq raw field fieldRange (normal_ratio_rounded_grid_range _ _ hn hd)
    exact ((congrArg (Kikizake.Float.ex F) eqBits).trans packed).trans
      (congrArg (fun exp : Int => field - 150 + exp) step.symm)
  have carrySmall : carry ≤ 1 := by dsimp only [carry]; split <;> decide
  have pMin : 23 ≤ p := by dsimp only [p,displacementPrecision]; split <;> decide
  have powerLarge : 23 ≤ sharedPower := by dsimp only [sharedPower]; omega
  have powerCast : (sharedPower : Int) = 150 - (ne : Int) + p + ((de : Int) - oe) := by
    dsimp only [sharedPower,dxPower,offsetPower]
    omega
  have exponent : field - 150 + (carry : Int) + ((oe : Int) - 150) =
      -((sharedPower - carry : Nat) : Int) := by
    have base : field - 150 = (ne : Int) - (de : Int) - p := by
      dsimp only [field,p,displacementPrecision]
      split <;> omega
    omega
  have neg : ¬ 0 ≤ -((sharedPower - carry : Nat) : Int) := by omega
  have exponentNat : (-(-((sharedPower - carry : Nat) : Int))).toNat = sharedPower - carry := by omega
  have coarse : coarseRatioNumerator n d = n * 2 ^ p := by
    dsimp only [coarseRatioNumerator,p,displacementPrecision]
    split <;> rfl
  have upper := normal_ramp_sse_projected_offset_bound n d o ne de oe hn hd ho hne hde
    atLimit exponentOrder sameExponent fieldRange
  change o * (Kikizake.Float.sig F slope * 2 ^ (Kikizake.Float.ex F slope -
    ((ne : Int) - (de : Int) - p)).toNat) * 65536 ≤
    (coarseRatioNumerator n d * 65536 + 2 ^ (dxPower + p)) * 2 ^ offsetPower at upper
  have base : (ne : Int) - (de : Int) - p = field - 150 := by
    dsimp only [field,p,displacementPrecision]
    split <;> omega
  have difference : field - 150 + (carry : Int) - (field - 150) = carry := by omega
  rw [base, actualExp, difference, Int.toNat_natCast, coarse] at upper
  have bound := product_rational_bound_from_coarse_grid _ _ _ _ _ _ _ (by omega : carry ≤ sharedPower) upper
  obtain ⟨_,_,_,offsetSig,offsetExp⟩ := binary32_positive_normal_parts o oe ho hoe
  have actualScale : Kikizake.Float.ex F slope + Kikizake.Float.ex F (normalBinary32 o oe) =
      -((sharedPower - carry : Nat) : Int) :=
    (congrArg (fun q : Int => q + Kikizake.Float.ex F (normalBinary32 o oe)) actualExp).trans
      ((congrArg (fun q : Int => field - 150 + (carry : Int) + q) offsetExp).trans exponent)
  have powers : Kikizake.Float.pow2 (Kikizake.Float.ex F slope + Kikizake.Float.ex F (normalBinary32 o oe)) =
      (1, 2 ^ (sharedPower - carry)) := by
    refine (congrArg Kikizake.Float.pow2 actualScale).trans ?_
    simp only [Kikizake.Float.pow2, neg, ite_false, exponentNat]
  have scaled : normalSsePartialExact n d o ne de oe =
      (Kikizake.Float.sig F slope * o, 2 ^ (sharedPower - carry)) := by
    let sig := Kikizake.Float.sig F slope
    calc
      _ = (sig * Kikizake.Float.sig F (normalBinary32 o oe) * 1, 2 ^ (sharedPower - carry)) :=
        congrArg (fun pow : Nat × Nat =>
          (sig * Kikizake.Float.sig F (normalBinary32 o oe) * pow.1, pow.2)) powers
      _ = (sig * o, 2 ^ (sharedPower - carry)) :=
        (congrArg (fun head => (head, 2 ^ (sharedPower - carry))) (Nat.mul_one _)).trans
          (congrArg (fun off => (sig * off, 2 ^ (sharedPower - carry))) offsetSig)
  exact (congrArg (fun ratio : Nat × Nat => ratio.1 * 65536 * 2 ^ dxPower ≤
    (n * 65536 + 2 ^ dxPower) * ratio.2) scaled).mpr bound


private theorem packed_normal_quotient_finite (raw : Nat) (field : Int)
    (h : 1 ≤ field ∧ field ≤ 253) (hr : 8388608 ≤ raw ∧ raw ≤ 16777216) :
    Kikizake.Float.sign ⟨23,8⟩ (packNormalQuotient raw field) = false ∧
      Kikizake.Float.isNaN ⟨23,8⟩ (packNormalQuotient raw field) = false ∧
      Kikizake.Float.isInf ⟨23,8⟩ (packNormalQuotient raw field) = false := by
  by_cases carry : raw = 16777216
  · have fit : 1 ≤ (field + 1).toNat ∧ (field + 1).toNat ≤ 254 := by omega
    obtain ⟨sign,nan,inf,_,_⟩ := binary32_positive_normal_parts 8388608 (field + 1).toNat (by decide) fit
    unfold packNormalQuotient
    rw [ite_eq_left carry]
    exact ⟨sign,nan,inf⟩
  · have fit : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
    obtain ⟨sign,nan,inf,_,_⟩ := binary32_positive_normal_parts raw field.toNat ⟨hr.1, by omega⟩ fit
    unfold packNormalQuotient
    rw [ite_eq_right carry]
    exact ⟨sign,nan,inf⟩

private theorem finite_positive_product_rounds_ratio (x y : Nat)
    (hx : Kikizake.Float.sign ⟨23,8⟩ x = false ∧ Kikizake.Float.isNaN ⟨23,8⟩ x = false ∧
      Kikizake.Float.isInf ⟨23,8⟩ x = false)
    (hy : Kikizake.Float.sign ⟨23,8⟩ y = false ∧ Kikizake.Float.isNaN ⟨23,8⟩ y = false ∧
      Kikizake.Float.isInf ⟨23,8⟩ y = false) :
    let ratio := positiveBinary32ProductRatio x y
    Kikizake.Float.mul ⟨23,8⟩ x y = Kikizake.Float.round ⟨23,8⟩ false ratio.1 ratio.2 := by
  have sign : (Kikizake.Float.sign ⟨23,8⟩ x != Kikizake.Float.sign ⟨23,8⟩ y) = false := by
    rw [hx.1,hy.1]
    rfl
  let ratio := positiveBinary32ProductRatio x y
  exact (finite_mul_uses_exact_product _ x y hx.2.1 hy.2.1 hx.2.2 hy.2.2).trans
    (congrArg (fun sign => Kikizake.Float.round ⟨23,8⟩ sign ratio.1 ratio.2) sign)

/-- The binary32 partial product rounds the same rational as the
positive-row displacement bound. -/
theorem normal_sse_projected_product_rounds_exact_ratio (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let ratio := normalSsePartialExact n d o ne de oe
    Kikizake.Float.mul F (normalSseQuotient n d ne de) (normalBinary32 o oe) =
      Kikizake.Float.round F false ratio.1 ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := normalSseQuotient n d ne de
  let offset := normalBinary32 o oe
  let raw := gridRoundEven (coarseRatioNumerator n d) d
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  have word : slope = packNormalQuotient raw field :=
    normal_sse_quotient_matches_displacement_grid _ _ _ _ hn hd hne hde fieldRange
  have parts : Kikizake.Float.sign F slope = false ∧ Kikizake.Float.isNaN F slope = false ∧
    Kikizake.Float.isInf F slope = false :=
    (congrArg (fun bits => Kikizake.Float.sign F bits = false ∧ Kikizake.Float.isNaN F bits = false ∧
      Kikizake.Float.isInf F bits = false) word).mpr
      (packed_normal_quotient_finite _ _ fieldRange (normal_ratio_rounded_grid_range _ _ hn hd))
  obtain ⟨offsetSign,offsetNaN,offsetInf,_,_⟩ := binary32_positive_normal_parts o oe ho hoe
  exact finite_positive_product_rounds_ratio slope offset parts ⟨offsetSign,offsetNaN,offsetInf⟩

private theorem normal_binary32_fits_magnitude (m e : Nat)
    (hm : 8388608 ≤ m ∧ m < 16777216) (he : 1 ≤ e ∧ e ≤ 254) :
    normalBinary32 m e < Kikizake.Float.sbit ⟨23,8⟩ := by
  change e * 8388608 + (m - 8388608) < 2147483648
  omega
private theorem divide_finite_by_positive_with_sign (F : Kikizake.Float.Fmt) (x y : Nat) (s : Bool)
    (xFits : x < Kikizake.Float.sbit F) (ySign : Kikizake.Float.sign F y = false)
    (xNaN : Kikizake.Float.isNaN F x = false) (yNaN : Kikizake.Float.isNaN F y = false)
    (xInf : Kikizake.Float.isInf F x = false) (yInf : Kikizake.Float.isInf F y = false)
    (yNz : Kikizake.Float.sig F y ≠ 0) :
    Kikizake.Float.div F (attachFloatSign F s x) y =
      attachFloatSign F s (Kikizake.Float.div F x y) := by
  obtain ⟨xSign,xField,xFrac⟩ := attach_float_sign_fields F x s xFits
  obtain ⟨xPositive,_,_⟩ := attach_float_sign_fields F x false xFits
  have posX : Kikizake.Float.sign F x = false := by simpa [attachFloatSign] using xPositive
  have sxNaN : Kikizake.Float.isNaN F (attachFloatSign F s x) = false := by
    simpa only [Kikizake.Float.isNaN, xField, xFrac] using xNaN
  have sxInf : Kikizake.Float.isInf F (attachFloatSign F s x) = false := by
    simpa only [Kikizake.Float.isInf, xField, xFrac] using xInf
  have sameSign : (s != false) = s := by cases s <;> decide
  rw [finite_nonzero_div_uses_exact_ratio _ _ _ sxNaN yNaN sxInf yInf yNz,
    finite_nonzero_div_uses_exact_ratio _ _ _ xNaN yNaN xInf yInf yNz, xSign, ySign, posX]
  simp only [Kikizake.Float.sig, Kikizake.Float.ex, xField, xFrac, sameSign,
    show (false != false) = false by decide, round_attach_sign _ s]
  rfl

private def signedNormalSseQuotient (n d ne de : Nat) (negative : Bool) : Nat :=
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  Kikizake.Float.div F (attachFloatSign F negative (normalBinary32 n ne)) (normalBinary32 d de)

/-- With a positive normal edge height, the sign of a normal horizontal
delta changes only the sign of the SSE quotient. -/
theorem normal_sse_quotient_sign_is_numerator_sign (n d ne de : Nat) (negative : Bool)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254) :
    signedNormalSseQuotient n d ne de negative =
      attachFloatSign ⟨23,8⟩ negative (normalSseQuotient n d ne de) := by
  obtain ⟨_,nNaN,nInf,_,_⟩ := binary32_positive_normal_parts n ne hn hne
  obtain ⟨dSign,dNaN,dInf,dSig,_⟩ := binary32_positive_normal_parts d de hd hde
  have fit := normal_binary32_fits_magnitude n ne hn hne
  have nonzero : Kikizake.Float.sig ⟨23,8⟩ (normalBinary32 d de) ≠ 0 := by
    rw [dSig]
    omega
  exact divide_finite_by_positive_with_sign _ _ _ negative fit dSign nNaN dNaN nInf dInf nonzero

private theorem packed_normal_quotient_fits_magnitude (raw : Nat) (field : Int)
    (h : 1 ≤ field ∧ field ≤ 253) (hr : 8388608 ≤ raw ∧ raw ≤ 16777216) :
    packNormalQuotient raw field < Kikizake.Float.sbit ⟨23,8⟩ := by
  change packNormalQuotient raw field < 2147483648
  unfold packNormalQuotient
  split
  · change (field + 1).toNat * 8388608 + (8388608 - 8388608) < 2147483648
    omega
  · change field.toNat * 8388608 + (raw - 8388608) < 2147483648
    omega

private theorem signed_product_rounds_the_same_ratio (F : Kikizake.Float.Fmt)
    (x y numerator denominator : Nat) (negative : Bool)
    (xFits : x < Kikizake.Float.sbit F) (yFits : y < Kikizake.Float.sbit F)
    (xNaN : Kikizake.Float.isNaN F x = false) (yNaN : Kikizake.Float.isNaN F y = false)
    (xInf : Kikizake.Float.isInf F x = false) (yInf : Kikizake.Float.isInf F y = false)
    (positive : Kikizake.Float.mul F x y = Kikizake.Float.round F false numerator denominator) :
    Kikizake.Float.mul F (attachFloatSign F negative x) y =
      Kikizake.Float.round F negative numerator denominator := by
  have mul := finite_multiply_with_signs F x y negative false xFits yFits xNaN yNaN xInf yInf
  have yUnchanged : attachFloatSign F false y = y := by simp [attachFloatSign]
  have sign : (negative != false) = negative := by cases negative <;> decide
  exact ((congrArg (Kikizake.Float.mul F (attachFloatSign F negative x)) yUnchanged).symm.trans
    mul).trans ((congrArg (fun s => attachFloatSign F s (Kikizake.Float.mul F x y)) sign).trans
      ((congrArg (attachFloatSign F negative) positive).trans (round_attach_sign F negative numerator denominator).symm))


/-- Both signs of a normal horizontal delta give the same exact
partial-product magnitude, with the delta's sign at binary32 rounding. -/
theorem signed_sse_projected_product_rounds_exact_ratio (n d o ne de oe : Nat) (negative : Bool)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let ratio := normalSsePartialExact n d o ne de oe
    Kikizake.Float.mul F (signedNormalSseQuotient n d ne de negative) (normalBinary32 o oe) =
      Kikizake.Float.round F negative ratio.1 ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := normalSseQuotient n d ne de
  let offset := normalBinary32 o oe
  let ratio := normalSsePartialExact n d o ne de oe
  let raw := gridRoundEven (coarseRatioNumerator n d) d
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  have word : slope = packNormalQuotient raw field :=
    normal_sse_quotient_matches_displacement_grid _ _ _ _ hn hd hne hde fieldRange
  have rawRange := normal_ratio_rounded_grid_range _ _ hn hd
  have slopeFits : slope < Kikizake.Float.sbit F :=
    (congrArg (fun w => w < Kikizake.Float.sbit F) word).mpr
      (packed_normal_quotient_fits_magnitude _ _ fieldRange rawRange)
  have slopeFinite : Kikizake.Float.isNaN F slope = false ∧ Kikizake.Float.isInf F slope = false :=
    (congrArg (fun bits => Kikizake.Float.isNaN F bits = false ∧ Kikizake.Float.isInf F bits = false) word).mpr
      (packed_normal_quotient_finite _ _ fieldRange rawRange).2
  obtain ⟨_,offsetNaN,offsetInf,_,_⟩ := binary32_positive_normal_parts o oe ho hoe
  have offsetFits := normal_binary32_fits_magnitude o oe ho hoe
  have quotient := normal_sse_quotient_sign_is_numerator_sign n d ne de negative hn hd hne hde
  have pos := normal_sse_projected_product_rounds_exact_ratio n d o ne de oe hn hd ho hne hde hoe fieldRange
  exact (congrArg (fun w => Kikizake.Float.mul F w offset) quotient).trans
    (signed_product_rounds_the_same_ratio F slope offset ratio.1 ratio.2 negative slopeFits offsetFits
      slopeFinite.1 offsetNaN slopeFinite.2 offsetInf pos)

private theorem positive_product_ratio_has_decoded_values (x y sx sy denPower : Nat)
    (hx : Kikizake.Float.sig ⟨23,8⟩ x = sx)
    (hy : Kikizake.Float.sig ⟨23,8⟩ y = sy)
    (exponent : Kikizake.Float.ex ⟨23,8⟩ x + Kikizake.Float.ex ⟨23,8⟩ y = -(denPower : Int))
    (powerPositive : 0 < denPower) :
    positiveBinary32ProductRatio x y = (sx * sy, 2 ^ denPower) := by
  have neg : ¬ 0 ≤ -(denPower : Int) := by omega
  have shift : (-(-(denPower : Int))).toNat = denPower := by omega
  unfold positiveBinary32ProductRatio
  dsimp only
  rw [hx, hy, exponent]
  simp only [Kikizake.Float.pow2, neg, ite_false, shift, Nat.mul_one]

private theorem x87_shared_power_int (ne de oe p : Nat)
    (dxExponent : ne ≤ 150) (heightOrder : oe ≤ de) :
    ((150 - ne + p + (de - oe) : Nat) : Int) =
      150 - (ne : Int) + p + ((de : Int) - oe) := by omega

private theorem x87_product_exponent (field power p ne de oe : Int)
    (fieldEq : field - 150 = ne - de - p)
    (powerEq : power = 150 - ne + p + (de - oe)) :
    field - 150 + (oe - 150) = -power := by omega

/-- The exact normal x87 partial product in pixel units lies within the
full horizontal displacement. The proof applies before binary32 rounding. -/
theorem normal_x87_projected_exact_product_does_not_overshoot (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 135)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (offsetOrder : oe ≤ de)
    (sameExponent : oe = de → o ≤ d)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let ratio := positiveBinary32ProductRatio (scaledX87Division n d ne de) (normalBinary32 o oe)
    ratio.1 * 2 ^ (150 - ne) ≤ n * ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := scaledX87Division n d ne de
  let offset := normalBinary32 o oe
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let q := coarseRatioNumerator n d / d
  let p := displacementPrecision n d
  let dxPower := 150 - ne
  let offsetPower := de - oe
  let sharedPower := dxPower + p + offsetPower
  have hField : 1 ≤ field ∧ field ≤ 253 := fieldRange
  have fieldFit : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
  have qFit : 8388608 ≤ q ∧ q < 16777216 := coarseRatioSignificandRange _ _ hn hd
  have actualWord : slope = normalBinary32 q field.toNat :=
    normal_x87_word_on_coarse_grid n d ne de hn hd ⟨hne.1,by omega⟩ hde fieldRange
  obtain ⟨_,_,_,wordSig,wordExp⟩ := binary32_positive_normal_parts q field.toNat qFit fieldFit
  obtain ⟨_,_,_,offsetSig,offsetExp⟩ := binary32_positive_normal_parts o oe ho hoe
  have pMin : 23 ≤ p := by dsimp only [p,displacementPrecision]; split <;> decide
  have powerPositive : 0 < sharedPower := by dsimp only [sharedPower]; omega
  have powerCast : (sharedPower : Int) = 150 - (ne : Int) + p + ((de : Int) - oe) := by
    exact x87_shared_power_int ne de oe p (Nat.le_trans hne.2 (by decide)) offsetOrder
  have fieldNat : (field.toNat : Int) = field := Int.toNat_of_nonneg (Int.le_trans (by decide) hField.1)
  have relation : field - 150 = (ne : Int) - (de : Int) - p := by
    dsimp only [field,p,displacementPrecision]
    split <;> omega
  have exponent : (field.toNat : Int) - 150 + ((oe : Int) - 150) = -(sharedPower : Int) := by
    rw [fieldNat]
    exact x87_product_exponent field sharedPower p ne de oe relation powerCast
  have slopeExp : Kikizake.Float.ex F slope = (field.toNat : Int) - 150 :=
    (congrArg (Kikizake.Float.ex F) actualWord).trans wordExp
  have actualExp : Kikizake.Float.ex F slope + Kikizake.Float.ex F offset = -(sharedPower : Int) :=
    (congrArg (fun e : Int => e + Kikizake.Float.ex F offset) slopeExp).trans
      ((congrArg (fun e : Int => (field.toNat : Int) - 150 + e) offsetExp).trans exponent)
  have ratio : positiveBinary32ProductRatio slope offset = (q * o, 2 ^ sharedPower) :=
    positive_product_ratio_has_decoded_values slope offset q o sharedPower
      ((congrArg (Kikizake.Float.sig F) actualWord).trans wordSig) offsetSig actualExp powerPositive
  have coarse : coarseRatioNumerator n d = n * 2 ^ p := by
    dsimp only [coarseRatioNumerator,p,displacementPrecision]
    split <;> rfl
  have bound := chopped_ramp_partial_product_bound n d o (2 ^ offsetPower) hd
    (normal_offset_in_height_units _ _ _ _ ho hd offsetOrder sameExponent)
  change o * q ≤ coarseRatioNumerator n d * 2 ^ offsetPower at bound
  rw [coarse] at bound
  have final : q * o * 2 ^ dxPower ≤ n * 2 ^ sharedPower := by
    calc
      _ = o * q * 2 ^ dxPower := by ac_rfl
      _ ≤ (n * 2 ^ p * 2 ^ offsetPower) * 2 ^ dxPower := Nat.mul_le_mul_right _ bound
      _ = n * 2 ^ sharedPower := by
        dsimp only [sharedPower]
        rw [Nat.pow_add, Nat.pow_add]
        ac_rfl
  exact (congrArg (fun pair : Nat × Nat => pair.1 * 2 ^ dxPower ≤ n * pair.2) ratio).mpr final

/-- The x87 normal slope is multiplied by the offset in binary32, rounding
the exact rational covered by the no-overshoot theorem. -/
theorem normal_x87_projected_product_rounds_exact_ratio (n d o ne de oe : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let slope := scaledX87Division n d ne de
    let offset := normalBinary32 o oe
    let ratio := positiveBinary32ProductRatio slope offset
    Kikizake.Float.mul F slope offset = Kikizake.Float.round F false ratio.1 ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := scaledX87Division n d ne de
  let offset := normalBinary32 o oe
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let q := coarseRatioNumerator n d / d
  have hField : 1 ≤ field ∧ field ≤ 253 := fieldRange
  have fieldFit : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
  have qFit : 8388608 ≤ q ∧ q < 16777216 := coarseRatioSignificandRange _ _ hn hd
  have actualWord : slope = normalBinary32 q field.toNat :=
    normal_x87_word_on_coarse_grid n d ne de hn hd hne hde fieldRange
  obtain ⟨wordSign,wordNaN,wordInf,_,_⟩ := binary32_positive_normal_parts q field.toNat qFit fieldFit
  obtain ⟨offSign,offNaN,offInf,_,_⟩ := binary32_positive_normal_parts o oe ho hoe
  have slopeParts : Kikizake.Float.sign F slope = false ∧ Kikizake.Float.isNaN F slope = false ∧
    Kikizake.Float.isInf F slope = false :=
    (congrArg (fun bits => Kikizake.Float.sign F bits = false ∧ Kikizake.Float.isNaN F bits = false ∧
      Kikizake.Float.isInf F bits = false) actualWord).mpr ⟨wordSign,wordNaN,wordInf⟩
  exact finite_positive_product_rounds_ratio slope offset slopeParts ⟨offSign,offNaN,offInf⟩

private theorem scaled_binary64_ratio_fits_magnitude (n d ns ds : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216) (hd : 8388608 ≤ d ∧ d < 16777216)
    (normalResult : 897 ≤ (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    Kikizake.Float.round ⟨52,11⟩ false (n * 2 ^ ns) (d * 2 ^ ds) <
      Kikizake.Float.sbit ⟨52,11⟩ := by
  rw [scaled_ratio_rounded_binary64 n d ns ds hn hd normalResult]
  have fine := fineRatioSignificandRange n d hn hd
  change ((ns : Int) - (ds : Int) + (if d ≤ n then 1023 else 1022)).toNat *
    4503599627370496 + (gridRoundEven (coarseRatioNumerator n d * 536870912) d -
    4503599627370496) < 9223372036854775808
  omega

private theorem widened_division_fits_magnitude (n d ne de : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216) (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254) (hde : 1 ≤ de ∧ de ≤ 254)
    (normalResult : 897 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    Kikizake.Float.div ⟨52,11⟩ (widenNormalToBinary64 n ne) (widenNormalToBinary64 d de) <
      Kikizake.Float.sbit ⟨52,11⟩ := by
  rw [widened_division_rounds_the_scaled_ratio _ _ _ _ hn hd hne hde]
  by_cases order : de ≤ ne
  · have positive : 0 ≤ (ne : Int) - (de : Int) := by omega
    have shift : ((29 + (ne - de) : Nat) : Int) - ((29 : Nat) : Int) =
        (ne : Int) - (de : Int) := by omega
    simp only [Kikizake.Float.pow2,positive,ite_true,Int.toNat_sub,Nat.mul_one]
    rw [show n * 536870912 * 2 ^ (ne-de) = n * 2 ^ (29 + (ne-de)) by
      rw [Nat.mul_assoc,Nat.pow_add]]
    exact scaled_binary64_ratio_fits_magnitude n d (29 + (ne-de)) 29 hn hd (by rwa [shift])
  · have negative : ¬ 0 ≤ (ne : Int) - (de : Int) := by omega
    have rev : -((ne : Int) - (de : Int)) = (de : Int) - (ne : Int) := by omega
    have shift : ((29 : Nat) : Int) - ((29 + (de - ne) : Nat) : Int) =
        (ne : Int) - (de : Int) := by omega
    simp only [Kikizake.Float.pow2,negative,ite_false,rev,Int.toNat_sub,Nat.mul_one]
    rw [show d * 536870912 * 2 ^ (de-ne) = d * 2 ^ (29 + (de-ne)) by
      rw [Nat.mul_assoc,Nat.pow_add]]
    exact scaled_binary64_ratio_fits_magnitude n d 29 (29 + (de-ne)) hn hd (by rwa [shift])

private theorem chop_normal_magnitude_after_attaching_sign (w : Nat) (negative : Bool) :
    chopPositiveNormalWord (attachFloatSign ⟨52,11⟩ negative w) = chopPositiveNormalWord w := by
  cases negative
  · simp only [attachFloatSign, Bool.false_eq_true, ite_false, Nat.zero_add]
  · change (((9223372036854775808 + w) >>> 52) % 2048 - 896) * 8388608 +
      ((9223372036854775808 + w) >>> 29) % 8388608 = _
    unfold chopPositiveNormalWord
    simp only [Nat.shiftRight_eq_div_pow]
    rw [show (2 : Nat)^52 = 4503599627370496 by decide,
      show (2 : Nat)^29 = 536870912 by decide]
    have exponent : (9223372036854775808 + w) / 4503599627370496 % 2048 =
        w / 4503599627370496 % 2048 := by
      rw [show (9223372036854775808 : Nat) = 4503599627370496 * 2048 by decide,
        Nat.mul_add_div (by decide : 0 < 4503599627370496),
        Nat.add_mod, Nat.mod_self, Nat.zero_add, Nat.mod_mod]
    have fraction : (9223372036854775808 + w) / 536870912 % 8388608 =
        w / 536870912 % 8388608 := by
      rw [show (9223372036854775808 : Nat) = 536870912 * 17179869184 by decide,
        Nat.mul_add_div (by decide : 0 < 536870912),
        Nat.add_mod, show (17179869184 : Nat) % 8388608 = 0 by decide, Nat.zero_add, Nat.mod_mod]
    rw [exponent,fraction]

private theorem widened_normal_fits_magnitude (n ne : Nat)
    (hn : 8388608 ≤ n ∧ n < 16777216) (hne : 1 ≤ ne ∧ ne ≤ 254) :
    widenNormalToBinary64 n ne < Kikizake.Float.sbit ⟨52,11⟩ := by
  change (ne + 896) * 4503599627370496 + (n - 8388608) * 536870912 < 9223372036854775808
  omega

private def signedScaledX87Division (n d ne de : Nat) (negative : Bool) : Nat :=
  let F : Kikizake.Float.Fmt := ⟨52,11⟩
  let word := Kikizake.Float.div F (attachFloatSign F negative (widenNormalToBinary64 n ne))
    (widenNormalToBinary64 d de)
  attachFloatSign ⟨23,8⟩ (Kikizake.Float.sign F word) (chopPositiveNormalWord word)

/-- In the normal x87 path, widening, dividing and chopping a signed delta
changes the quotient's sign without changing the truncated significand. -/
theorem normal_x87_quotient_sign_is_numerator_sign (n d ne de : Nat) (negative : Bool)
    (hn : 8388608 ≤ n ∧ n < 16777216) (hd : 8388608 ≤ d ∧ d < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254) (hde : 1 ≤ de ∧ de ≤ 254)
    (normalResult : 897 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) < 1151) :
    signedScaledX87Division n d ne de negative =
      attachFloatSign ⟨23,8⟩ negative (scaledX87Division n d ne de) := by
  let F : Kikizake.Float.Fmt := ⟨52,11⟩
  let x := widenNormalToBinary64 n ne
  let y := widenNormalToBinary64 d de
  let word := Kikizake.Float.div F x y
  obtain ⟨_,xNaN,xInf,_,_⟩ := widened_normal_significand_and_exponent n ne hn hne
  obtain ⟨ySign,yNaN,yInf,ySig,_⟩ := widened_normal_significand_and_exponent d de hd hde
  have xFits : x < Kikizake.Float.sbit F := widened_normal_fits_magnitude n ne hn hne
  have nonzero : Kikizake.Float.sig F y ≠ 0 :=
    (congrArg (fun z : Nat => z ≠ 0) ySig).mpr
      (Nat.ne_of_gt (Nat.mul_pos (Nat.lt_of_lt_of_le (by decide : 0 < 8388608) hd.1) (by decide)))
  have division : Kikizake.Float.div F (attachFloatSign F negative x) y = attachFloatSign F negative word :=
    divide_finite_by_positive_with_sign F x y negative xFits ySign xNaN yNaN xInf yInf nonzero
  have wordFits : word < Kikizake.Float.sbit F :=
    widened_division_fits_magnitude n d ne de hn hd hne hde normalResult
  have sign := (attach_float_sign_fields F word negative wordFits).1
  change attachFloatSign ⟨23,8⟩ (Kikizake.Float.sign F (Kikizake.Float.div F (attachFloatSign F negative x) y))
    (chopPositiveNormalWord (Kikizake.Float.div F (attachFloatSign F negative x) y)) =
      attachFloatSign ⟨23,8⟩ negative (chopPositiveNormalWord word)
  rw [division,sign,chop_normal_magnitude_after_attaching_sign]


/-- The signed normal x87 partial product rounds the unchanged magnitude
with the horizontal displacement's sign. -/
theorem signed_x87_projected_product_rounds_exact_ratio (n d o ne de oe : Nat) (negative : Bool)
    (hn : 8388608 ≤ n ∧ n < 16777216)
    (hd : 8388608 ≤ d ∧ d < 16777216)
    (ho : 8388608 ≤ o ∧ o < 16777216)
    (hne : 1 ≤ ne ∧ ne ≤ 254)
    (hde : 1 ≤ de ∧ de ≤ 254)
    (hoe : 1 ≤ oe ∧ oe ≤ 254)
    (fieldRange : 1 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126) ≤ 253) :
    let F : Kikizake.Float.Fmt := ⟨23,8⟩
    let ratio := positiveBinary32ProductRatio (scaledX87Division n d ne de) (normalBinary32 o oe)
    Kikizake.Float.mul F (signedScaledX87Division n d ne de negative) (normalBinary32 o oe) =
      Kikizake.Float.round F negative ratio.1 ratio.2 := by
  let F : Kikizake.Float.Fmt := ⟨23,8⟩
  let slope := scaledX87Division n d ne de
  let offset := normalBinary32 o oe
  let ratio := positiveBinary32ProductRatio slope offset
  let field : Int := (ne : Int) - (de : Int) + (if d ≤ n then 127 else 126)
  let q := coarseRatioNumerator n d / d
  have fieldFit : 1 ≤ field.toNat ∧ field.toNat ≤ 254 := by omega
  have qFit := coarseRatioSignificandRange n d hn hd
  have word : slope = normalBinary32 q field.toNat :=
    normal_x87_word_on_coarse_grid n d ne de hn hd hne hde fieldRange
  have slopeFits : slope < Kikizake.Float.sbit F :=
    (congrArg (fun w => w < Kikizake.Float.sbit F) word).mpr
      (normal_binary32_fits_magnitude q field.toNat qFit fieldFit)
  obtain ⟨_,slopeNaN,slopeInf,_,_⟩ :=
    binary32_positive_normal_parts q field.toNat qFit fieldFit
  obtain ⟨_,offsetNaN,offsetInf,_,_⟩ := binary32_positive_normal_parts o oe ho hoe
  have bias : (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) = field + 896 := by
    dsimp only [field]
    split <;> omega
  have normalResult : 897 ≤ (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) ∧
      (ne : Int) - (de : Int) + (if d ≤ n then 1023 else 1022) < 1151 := by
    rw [bias]
    omega
  have quotient := normal_x87_quotient_sign_is_numerator_sign
    n d ne de negative hn hd hne hde normalResult
  have pos := normal_x87_projected_product_rounds_exact_ratio n d o ne de oe hn hd ho hne hde hoe fieldRange
  exact (congrArg (fun w => Kikizake.Float.mul F w offset) quotient).trans
    (signed_product_rounds_the_same_ratio F slope offset ratio.1 ratio.2 negative slopeFits
      (normal_binary32_fits_magnitude o oe ho hoe)
      ((congrArg (Kikizake.Float.isNaN F) word).trans slopeNaN) offsetNaN
      ((congrArg (Kikizake.Float.isInf F) word).trans slopeInf) offsetInf pos)

def mirrors : List Mirror := [
  ⟨"d3d7.ramp_normalized_x87_division", fun
    | [a, b] => do
      let numerator ← nat a
      let denominator ← nat b
      if 8388608 ≤ numerator ∧ numerator < 16777216 ∧
          8388608 ≤ denominator ∧ denominator < 16777216 then
        pure [Int.ofNat (normalizedX87Division numerator denominator)]
      else none
    | _ => none⟩,
  ⟨"d3d7.ramp_scaled_x87_division", fun
    | [a, b, ax, bx] => do
      let numerator := a.natAbs
      let denominator ← nat b
      let ne ← nat ax
      let de ← nat bx
      let exponent := ax - bx + (if denominator ≤ numerator then 127 else 126)
      if 8388608 ≤ numerator ∧ numerator < 16777216 ∧
          8388608 ≤ denominator ∧ denominator < 16777216 ∧
          1 ≤ ne ∧ ne ≤ 254 ∧ 1 ≤ de ∧ de ≤ 254 ∧
          1 ≤ exponent ∧ exponent ≤ 254 then
        pure [Int.ofNat (signedScaledX87Division numerator denominator ne de (decide (a < 0)))]
      else none
    | _ => none⟩,
  ⟨"d3d7.ramp_widened_product", fun
    | [a, b, ax, bx] => do
      let m := a.natAbs
      let n := b.natAbs
      let em ← nat ax
      let en ← nat bx
      if 8388608 ≤ m ∧ m < 16777216 ∧ 8388608 ≤ n ∧ n < 16777216 ∧
          1 ≤ em ∧ em ≤ 254 ∧ 1 ≤ en ∧ en ≤ 254 ∧ em + en ≤ 300 then
        let product := signedWidenedRampProduct m n em en (decide (a < 0)) (decide (b < 0))
        pure [Int.ofNat (product / 4294967296), Int.ofNat (product % 4294967296),
          Int.ofNat (narrowFiniteBinary64 product)]
      else none
    | _ => none⟩,
  ⟨"d3d7.ramp_sse_division", fun
    | [a, b, ax, bx] => do
      let n := a.natAbs
      let d ← nat b
      let ne ← nat ax
      let de ← nat bx
      let field := ax - bx + (if d ≤ n then 127 else 126)
      if 8388608 ≤ n ∧ n < 16777216 ∧ 8388608 ≤ d ∧ d < 16777216 ∧
          1 ≤ ne ∧ ne ≤ 254 ∧ 1 ≤ de ∧ de ≤ 254 ∧ 1 ≤ field ∧ field ≤ 253 then
        pure [Int.ofNat (signedNormalSseQuotient n d ne de (decide (a < 0)))]
      else none
    | _ => none⟩
]

end Kikizake.D3d7.RampSlope
