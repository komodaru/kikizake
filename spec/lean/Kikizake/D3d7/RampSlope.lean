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

def mirrors : List Mirror := [
  ⟨"d3d7.ramp_normalized_x87_division", fun
    | [a, b] => do
      let numerator ← nat a
      let denominator ← nat b
      if 8388608 ≤ numerator ∧ numerator < 16777216 ∧
          8388608 ≤ denominator ∧ denominator < 16777216 then
        pure [Int.ofNat (normalizedX87Division numerator denominator)]
      else none
    | _ => none⟩
]

end Kikizake.D3d7.RampSlope
