import Kikizake.GdiPlus.Inset
import Kikizake.GdiPlus.InsetTrace
import Kikizake.GdiPlus.Raster
import Kikizake.GdiPlus.WideRoute

/-! Inset widening clips the solid or dashed outline of each closed figure to the whole
path mask. Open figures use ordinary centered widening. -/
namespace Kikizake.GdiPlus.InsetRoute

open Kikizake.GdiPlus.Flatten
open Kikizake.GdiPlus.Inset
open Kikizake.GdiPlus.InsetTrace
open Kikizake.GdiPlus.Matrix
open Kikizake.GdiPlus.WideRoute

private def identity : List Nat := [one, 0, 0, one, 0, 0]

private def figClosed (f : List Pt) : Bool := (f.getLast?.map (·.close)).getD false

def hasClosedFigure (path : List Pt) : Bool := (figures path).any figClosed

/-- Render aliased device pixels using the path's integer bounding grid. -/
def deviceMask (r : Ops) (m : List Nat) (winding : Bool) (path : List Pt) : Option Mask := do
  let m16 := m.map (r.mul · k16)
  let figs ← (figures path).mapM (enumFig r m16)
  match figs.flatten with
  | [] => pure ⟨(0, 0), 0, 0, 0⟩
  | p :: rest =>
    let (lo, hi) := rest.foldl (fun (lo, hi) (x, y) =>
      ((min lo.1 x, min lo.2 y), (max hi.1 x, max hi.2 y))) (p, p)
    let (x0, y0) := (lo.1 / 16 - 1, lo.2 / 16 - 1)
    let w := (hi.1 / 16 + 2 - x0).toNat
    let h := (hi.2 / 16 + 2 - y0).toNat
    let moved := figs.map (·.map fun (x, y) => (i32 (x - x0 * 16), i32 (y - y0 * 16)))
    let cover := Raster.rasterize moved winding none w h
    let bits := cover.toList.zipIdx.foldl (fun acc (c, i) => if c == 0 then acc else acc + (1 <<< i)) 0
    pure ⟨(x0, y0), w, h, bits⟩

private def regionPoints (contours : List (List Cell)) : List Pt :=
  contours.flatMap fun f => f.zipIdx.map fun ((x, y), i) =>
    ⟨ofInt x, ofInt y, if i == 0 then 0 else 1, i + 1 == f.length⟩

private def insetPath (fuel : Nat) (d : Bool) (pen : Pen) (dash : Option DashStyle) (m : List Nat)
    (flatness : Nat) (winding : Bool) (path : List Pt) : Option (Except Int (List Pt)) := do
  let r := ops d
  match inverse r m with
  | none => pure (.error (-1))
  | some minv =>
    let outline p world :=
      match dash with
      | none => pure (centeredFromWorld d p m minv world)
      | some ds => dashedFromWorld fuel d p ds m minv world
    let world ← flattenedWorld d m minv flatness path
    if !hasClosedFigure world then
      outline pen world
    else
      let whole ← deviceMask r m winding path
      let double := { pen with width := r.add pen.width pen.width }
      let result : ExceptT Int Option (List (List Pt)) := (figures path).mapM fun f => do
        let world ← ExceptT.lift (flattenedWorld d m minv flatness f)
        if figClosed f then do
          let border ← ExceptT.mk (match dash with
            | some ds =>
              if (dashPattern ds).isSome then
                insetDashFromWorld fuel d pen ds m minv world
              else outline double world
            | none => outline double world)
          let own ← ExceptT.lift (deviceMask r identity true border)
          pure (regionPoints (← ExceptT.lift (insetRegion own whole)))
        else ExceptT.mk (outline pen world)
      result.run.map (·.map List.flatten)

def insetOutline (d : Bool) (pen : Pen) (m : List Nat) (flatness : Nat) (winding : Bool)
    (path : List Pt) : Option (List Int) :=
  (insetPath 0 d pen none m flatness winding path).map encodeOutline

def dashedInsetOutline (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (flatness : Nat) (winding : Bool) (path : List Pt) : Option (List Int) :=
  (insetPath fuel d pen (some dash) m flatness winding path).map encodeOutline

/-- Draw a widened inset pen with ordinary caps. The original fill mode builds
the aliased clip mask. The result contours then go through the wide-stroke fill. -/
def insetStrokeCoverage (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (winding : Bool) (path : List Pt) (rows : Option Nat) (w h : Nat) : Option (List Int) := do
  let outline ← insetPath fuel d pen (some dash) m 0x3e800000 winding path
  rasterStrokeCoverage d outline rows w h

theorem singular_inset_stroke_is_empty (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle)
    (m : List Nat) (winding : Bool) (path : List Pt) (rows : Option Nat) (w h : Nat)
    (hInv : inverse (ops d) m = none) :
    insetStrokeCoverage fuel d pen dash m winding path rows w h = some (List.replicate (w * h) 0) := by
  simp [insetStrokeCoverage, insetPath, rasterStrokeCoverage, hInv]

theorem open_figures_keep_the_centered_route (d : Bool) (pen : Pen) (m minv : List Nat)
    (flatness : Nat) (winding : Bool) (path world : List Pt)
    (hinv : inverse (ops d) m = some minv) (hworld : flattenedWorld d m minv flatness path = some world)
    (hopen : hasClosedFigure world = false) :
    insetOutline d pen m flatness winding path = centeredOutline d pen m flatness path := by
  simp [insetOutline, insetPath, centeredOutline, centeredPath, hinv, hworld, hopen, Option.pure_def]

theorem open_dashed_figures_keep_the_centered_route (fuel : Nat) (d : Bool) (pen : Pen)
    (dash : DashStyle) (m minv : List Nat) (flatness : Nat) (winding : Bool) (path world : List Pt)
    (hinv : inverse (ops d) m = some minv) (hworld : flattenedWorld d m minv flatness path = some world)
    (hopen : hasClosedFigure world = false) :
    dashedInsetOutline fuel d pen dash m flatness winding path =
      dashedOutline fuel d pen dash m flatness path := by
  cases ho : dashedFromWorld fuel d pen dash m minv world <;>
    simp [dashedInsetOutline, insetPath, dashedOutline, hinv, hworld, hopen, ho]

private def examplePen : Pen := ⟨one, 0x40800000, 0, 0, 0, []⟩
private def square : List Pt :=
  [⟨0, 0, 0, false⟩, ⟨0x40c00000, 0, 1, false⟩,
   ⟨0x40c00000, 0x40c00000, 1, false⟩, ⟨0, 0x40c00000, 1, true⟩]
private def nestedSquare : List Pt :=
  [⟨0x40000000, 0x40000000, 0, false⟩, ⟨0x40800000, 0x40000000, 1, false⟩,
   ⟨0x40800000, 0x40800000, 1, false⟩, ⟨0x40000000, 0x40800000, 1, true⟩]
private def openLine : List Pt := [⟨0xc0800000, 0x40000000, 0, false⟩, ⟨0xbf800000, 0x40000000, 1, false⟩]

private def squareRing : List Int :=
  [0, 0, 0, 1, 0, 0x40c00000, 1, 0x40c00000, 0x40c00000, 0x81, 0x40c00000, 0,
    0, 0x40a00000, 0x3f800000, 1, 0x40a00000, 0x40a00000,
    1, 0x3f800000, 0x40a00000, 0x81, 0x3f800000, 0x3f800000]

theorem square_inset_forms_a_ring :
    insetOutline false examplePen identity 0x3e800000 false square = some (0 :: squareRing) := by
  decide +kernel

/-- Duplicate source figures cancel in the Alternate mask and retain the ring in
the Winding mask. Winding at the drawing stage retains both resulting rings. -/
theorem inset_stroke_uses_source_fill_for_clip :
    let solid : DashStyle := ⟨0, 0, 0, []⟩
    let ring : List Int := [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1,
      1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1]
    insetStrokeCoverage 64 false examplePen solid identity false (square ++ square) none 6 6 =
      some (List.replicate 36 0) ∧
    insetStrokeCoverage 64 false examplePen solid identity true (square ++ square) none 6 6 =
      some ring := by
  decide +kernel

/-- The centered and clipped contours follow the two source figures in either order. -/
theorem mixed_path_keeps_figure_order :
    let centered : List Int := [0, 0xc0800000, 0x3fbffffc, 1, 0xbf800000, 0x3fbffffc,
      1, 0xbf800000, 0x40200002, 0x81, 0xc0800000, 0x40200002]
    insetOutline false examplePen identity 0x3e800000 false (openLine ++ square) =
      some (0 :: (centered ++ squareRing)) ∧
    insetOutline false examplePen identity 0x3e800000 false (square ++ openLine) =
      some (0 :: (squareRing ++ centered)) := by
  decide +kernel

/-- Two nested closed figures with the same winding can change the inset contours. -/
theorem nested_fill_mode_changes_contours :
    (insetOutline false examplePen identity 0x3e800000 false (square ++ nestedSquare)).map List.length = some 49 ∧
    (insetOutline false examplePen identity 0x3e800000 true (square ++ nestedSquare)).map List.length = some 37 := by
  decide +kernel

private theorem diagonal_matches_vertical (x y dx dy row : Int) (reverse : Bool)
    (h : 0 < dy) (eligible : dy = 1 ∨ dx = -1) :
    let top := (x, y)
    let bottom := (x + dx, y + dy)
    let corner := (x, y + dy)
    Raster.pixelGridCrossing (if reverse then bottom else top) (if reverse then top else bottom) row =
      Raster.pixelGridCrossing (if reverse then corner else top) (if reverse then top else corner) row := by
  dsimp only
  have diag := Raster.pixel_grid_crossing_exact x y dx dy row reverse h
  have vert := Raster.pixel_grid_crossing_exact x y 0 dy row reverse h
  dsimp only at diag vert
  simp only [Int.add_zero, Int.zero_mul, Int.zero_add] at vert
  rw [diag, vert]
  split
  · rename_i active
    have step : (dx * (row - y) + dy - 1) / dy = 0 := by
      rcases eligible with oneRow | toLeft
      · have sameRow : row = y := by omega
        simp [oneRow, sameRow]
      · apply Int.ediv_eq_zero_of_lt
        · simp only [toLeft, Int.neg_mul, Int.one_mul]
          omega
        · simp only [toLeft, Int.neg_mul, Int.one_mul]
          omega
    have zeroStep : (dy - 1) / dy = 0 := Int.ediv_eq_zero_of_lt (by omega) (by omega)
    rw [step, zeroStep]
  · rfl

/-- Each corner removed by DiagonalizePath has the same aliased crossing after
replacement by its diagonal, for every row and either traversal direction. -/
theorem bottom_corner_preserves_crossings (a q b : Cell) (row : Int)
    (eligible : bottomCorner a q b = true) :
    (Raster.pixelGridCrossing a b row).toList =
      (Raster.pixelGridCrossing a q row).toList ++ (Raster.pixelGridCrossing q b row).toList := by
  rcases a with ⟨ax, ay⟩
  rcases q with ⟨qx, qy⟩
  rcases b with ⟨bx, by_⟩
  simp only [bottomCorner] at eligible
  split at eligible
  · rename_i forward
    simp [and_assoc] at forward eligible
    obtain ⟨sameX, _, h, sameY, _⟩ := forward
    subst qx
    subst by_
    have eq := diagonal_matches_vertical ax ay (bx - ax) (qy - ay) row false (by omega) eligible
    have hx : ax + (bx - ax) = bx := by omega
    have hy : ay + (qy - ay) = qy := by omega
    simp [hx, hy] at eq
    rw [eq, Raster.pixel_grid_crossing_horizontal]
    simp
  · split at eligible
    · rename_i backward
      simp [and_assoc] at backward eligible
      obtain ⟨sameX, _, h, sameY, _⟩ := backward
      subst qx
      subst ay
      have eq := diagonal_matches_vertical bx by_ (ax - bx) (qy - by_) row true (by omega) eligible
      have hx : bx + (ax - bx) = ax := by omega
      have hy : by_ + (qy - by_) = qy := by omega
      simp [hx, hy] at eq
      rw [eq, Raster.pixel_grid_crossing_horizontal]
      rfl
    · contradiction

/-- Equal rational crossings have equal ceilings. -/
private theorem ceiling_eq_of_cross_product (a b d e : Int) (hd : 0 < d) (he : 0 < e)
    (ratio : a * e = b * d) :
    (a + d - 1) / d = (b + e - 1) / e := by
  let q := (a + d - 1) / d
  have qb := (Int.ediv_eq_iff_of_pos hd).1 (show (a + d - 1) / d = q from rfl)
  have lo : (q - 1) * d < a := by
    rw [Int.sub_mul, Int.one_mul]
    omega
  have hi : a ≤ q * d := by omega
  have lo' : (q - 1) * e < b := by
    apply Int.lt_of_mul_lt_mul_right _ (by omega : 0 ≤ d)
    calc
      (q - 1) * e * d = (q - 1) * d * e := by ac_rfl
      _ < a * e := Int.mul_lt_mul_of_pos_right lo he
      _ = b * d := ratio
  have hi' : b ≤ q * e := by
    apply Int.le_of_mul_le_mul_right _ hd
    calc
      b * d = a * e := ratio.symm
      _ ≤ (q * d) * e := Int.mul_le_mul_of_nonneg_right hi (by omega)
      _ = (q * e) * d := by ac_rfl
  symm
  change (b + e - 1) / e = q
  apply (Int.ediv_eq_iff_of_pos he).2
  rw [Int.sub_mul, Int.one_mul] at lo'
  exact ⟨by omega, by omega⟩

private theorem same_direction_positive_y (x y u v : Int) (hy : 0 < y)
    (cross : x * v = u * y) (dot : 0 < x * u + y * v) : 0 < v := by
  have pos := Int.mul_pos dot hy
  have product : (x * u + y * v) * y = (x * x + y * y) * v := by
    calc
      (x * u + y * v) * y = x * (u * y) + (y * y) * v := by
        rw [Int.add_mul]
        ac_rfl
      _ = (x * x + y * y) * v := by
        rw [← cross, Int.add_mul, Int.mul_assoc x x v]
  rw [product] at pos
  have norm : 0 ≤ x * x + y * y := by
    have hx := Int.sq_nonneg x
    have hy' := Int.sq_nonneg y
    simp only [Int.pow_succ, Int.pow_zero, Int.one_mul] at hx hy'
    omega
  by_cases hv : 0 < v
  · exact hv
  have wrong : v ≤ 0 := by omega
  have h0 := Int.mul_nonpos_of_nonneg_of_nonpos norm (by omega : v ≤ 0)
  omega

private theorem earlier_segment_crossing (dx dy ex ey k : Int) (hy : 0 < dy) (eyPos : 0 < ey)
    (ratio : dx * ey = ex * dy) :
    ((dx + ex) * k + (dy + ey) - 1) / (dy + ey) = (dx * k + dy - 1) / dy := by
  apply ceiling_eq_of_cross_product _ _ _ _ (by omega) hy
  calc
    (dx + ex) * k * dy = ((dx + ex) * dy) * k := by ac_rfl
    _ = (dx * (dy + ey)) * k := by rw [Int.add_mul, Int.mul_add, ratio]
    _ = (dx * k) * (dy + ey) := by ac_rfl

private theorem later_segment_crossing (dx dy ex ey k : Int) (hy : 0 < dy) (eyPos : 0 < ey)
    (ratio : dx * ey = ex * dy) :
    ((dx + ex) * (dy + k) + (dy + ey) - 1) / (dy + ey) = dx + (ex * k + ey - 1) / ey := by
  have expansion : (dx + ex) * (dy + k) + (dy + ey) - 1 =
      ((dx + ex) * k + (dy + ey) - 1) + dx * (dy + ey) := by
    have base : (dx + ex) * dy = dx * (dy + ey) := by rw [Int.add_mul, Int.mul_add, ratio]
    rw [Int.mul_add (dx + ex) dy k, base]
    omega
  rw [expansion, Int.add_mul_ediv_right _ _ (by omega : dy + ey ≠ 0)]
  have eq : ((dx + ex) * k + (dy + ey) - 1) / (dy + ey) = (ex * k + ey - 1) / ey := by
    apply ceiling_eq_of_cross_product _ _ _ _ (by omega) eyPos
    calc
      (dx + ex) * k * ey = ((dx + ex) * ey) * k := by ac_rfl
      _ = (ex * (dy + ey)) * k := by rw [Int.add_mul, Int.mul_add, ratio]
      _ = (ex * k) * (dy + ey) := by ac_rfl
  rw [eq, Int.add_comm]
  private def orientedCrossing (reverse : Bool) (a b : Int × Int) (row : Int) : Option (Int × Int) :=
  Raster.pixelGridCrossing (if reverse then b else a) (if reverse then a else b) row

private theorem split_collinear_positive_y (x y dx dy ex ey row : Int)
    (reverse : Bool) (hy : 0 < dy) (hp : 0 < ey) (ratio : dx * ey = ex * dy) :
    let a := (x, y)
    let mid := (x + dx, y + dy)
    let b := (x + (dx + ex), y + (dy + ey))
    (orientedCrossing reverse a b row).toList =
      if reverse then
        (orientedCrossing reverse mid b row).toList ++ (orientedCrossing reverse a mid row).toList
      else
        (orientedCrossing reverse a mid row).toList ++ (orientedCrossing reverse mid b row).toList := by
  dsimp only [orientedCrossing]
  have full := Raster.pixel_grid_crossing_exact x y (dx + ex) (dy + ey) row reverse (by omega)
  have early := Raster.pixel_grid_crossing_exact x y dx dy row reverse hy
  have late := Raster.pixel_grid_crossing_exact (x + dx) (y + dy) ex ey row reverse hp
  simp only [Int.add_assoc] at late
  dsimp only at full early
  rw [full, early, late]
  by_cases lo : y ≤ row
  · by_cases mid : row < y + dy
    · have hfull : y ≤ row ∧ row < y + (dy + ey) := by omega
      have hfront : y ≤ row ∧ row < y + dy := ⟨lo, mid⟩
      have cross := earlier_segment_crossing dx dy ex ey (row - y) hy hp ratio
      cases reverse <;> simp [hfull, hfront, cross]
    · by_cases hi : row < y + (dy + ey)
      · have hfull : y ≤ row ∧ row < y + (dy + ey) := ⟨lo, hi⟩
        have hback : y + dy ≤ row ∧ row < y + (dy + ey) := by omega
        have cross := later_segment_crossing dx dy ex ey (row - (y + dy)) hy hp ratio
        have steps : dy + (row - (y + dy)) = row - y := by omega
        rw [steps] at cross
        cases reverse <;> simp [hfull, mid, hback, cross]
      · simp [hi, mid]
  · have hback : ¬y + dy ≤ row := by omega
    simp [lo, hback]
theorem same_direction_preserves_crossings (a q b : Inset.Cell) (row : Int)
    (same : Inset.sameDirection (q.1 - a.1, q.2 - a.2) (b.1 - q.1, b.2 - q.2) = true) :
    (Raster.pixelGridCrossing a b row).toList =
      (Raster.pixelGridCrossing a q row).toList ++ (Raster.pixelGridCrossing q b row).toList := by
  rcases a with ⟨ax, ay⟩
  rcases q with ⟨qx, qy⟩
  rcases b with ⟨bx, by_⟩
  simp [Inset.sameDirection] at same
  obtain ⟨cross, dot⟩ := same
  have ratio : (qx - ax) * (by_ - qy) = (bx - qx) * (qy - ay) := by omega
  by_cases hi : ay < qy
  · have hj := same_direction_positive_y (qx - ax) (qy - ay) (bx - qx) (by_ - qy)
      (by omega) ratio dot
    have split := split_collinear_positive_y ax ay (qx - ax) (qy - ay) (bx - qx) (by_ - qy) row
      false (by omega) hj ratio
    have axq : ax + (qx - ax) = qx := by omega
    have ayq : ay + (qy - ay) = qy := by omega
    have axb : ax + (qx - ax + (bx - qx)) = bx := by omega
    have ayb : ay + (qy - ay + (by_ - qy)) = by_ := by omega
    simpa [orientedCrossing, axq, ayq, axb, ayb] using split
  · by_cases hz : ay = qy
    · subst ay
      simp at cross dot
      have hor : by_ - qy = 0 := by
        rcases Int.mul_eq_zero.mp cross with px | py
        · simp [px] at dot
        · exact py
      have eq : by_ = qy := by omega
      subst by_
      simp [Raster.pixel_grid_crossing_horizontal]
    · have ux : ax - qx = -(qx - ax) := by omega
      have uy : ay - qy = -(qy - ay) := by omega
      have vx : qx - bx = -(bx - qx) := by omega
      have vy : qy - by_ = -(by_ - qy) := by omega
      have reversedRatio : (ax - qx) * (qy - by_) = (qx - bx) * (ay - qy) := by
        simpa [ux, uy, vx, vy, Int.neg_mul, Int.mul_neg] using ratio
      have reversedDot : 0 < (ax - qx) * (qx - bx) + (ay - qy) * (qy - by_) := by
        simpa [ux, uy, vx, vy, Int.neg_mul, Int.mul_neg] using dot
      have hj := same_direction_positive_y (ax - qx) (ay - qy) (qx - bx) (qy - by_)
        (by omega) reversedRatio reversedDot
      have split := split_collinear_positive_y bx by_ (qx - bx) (qy - by_) (ax - qx) (ay - qy) row
        true hj (by omega) reversedRatio.symm
      have bxq : bx + (qx - bx) = qx := by omega
      have byq : by_ + (qy - by_) = qy := by omega
      have bxa : bx + (qx - bx + (ax - qx)) = ax := by omega
      have bya : by_ + (qy - by_ + (ay - qy)) = ay := by omega
      simpa [orientedCrossing, bxq, byq, bxa, bya] using split

private def edgeCrossing (row : Int) (a b : Cell) : List (Int × Int) :=
  (Raster.pixelGridCrossing a b row).toList

private def crossingsFrom (row : Int) (finish : Cell) : Cell → List Cell → List (Int × Int)
  | a, [] => edgeCrossing row a finish
  | a, b :: rest => edgeCrossing row a b ++ crossingsFrom row finish b rest

def contourCrossings (row : Int) : List Cell → List (Int × Int)
  | [] => []
  | p :: tail => crossingsFrom row p p tail

private theorem erase_crossings_from (row : Int) (finish : Cell) (n : Nat)
    (start : Cell) (tail : List Cell) (bound : n < tail.length)
    (replacePair : edgeCrossing row ((start :: tail).getD n finish) (tail.getD (n + 1) finish) =
      edgeCrossing row ((start :: tail).getD n finish) (tail.getD n finish) ++
        edgeCrossing row (tail.getD n finish) (tail.getD (n + 1) finish)) :
    crossingsFrom row finish start (tail.eraseIdx n) = crossingsFrom row finish start tail := by
  induction n generalizing start tail with
  | zero =>
    cases tail with
    | nil => simp at bound
    | cons q rest =>
      cases rest with
      | nil => simpa [crossingsFrom] using replacePair
      | cons b rest =>
        simp only [List.getD_cons_zero, List.getD_cons_succ] at replacePair
        simp only [List.eraseIdx_cons_zero, crossingsFrom]
        rw [replacePair, List.append_assoc]
  | succ n ih =>
    cases tail with
    | nil => simp at bound
    | cons a rest =>
      simp only [List.getD_cons_succ] at replacePair
      simp only [List.eraseIdx_cons_succ, crossingsFrom]
      rw [ih a rest (by simp at bound; omega) replacePair]

private theorem erase_contour_crossings (row : Int) (points : Array Cell) (i : Nat)
    (positive : 0 < i) (bound : i < points.size)
    (replacePair : edgeCrossing row (points.getD (i - 1) (0, 0)) (points.getD ((i + 1) % points.size) (0, 0)) =
      edgeCrossing row (points.getD (i - 1) (0, 0)) (points.getD i (0, 0)) ++
        edgeCrossing row (points.getD i (0, 0)) (points.getD ((i + 1) % points.size) (0, 0))) :
    contourCrossings row (points.eraseIdxIfInBounds i).toList = contourCrossings row points.toList := by
  cases i with
  | zero => omega
  | succ n =>
    cases hp : points.toList with
    | nil =>
      have size : points.size = 0 := by rw [← Array.length_toList, hp]; rfl
      omega
    | cons first tail =>
      have size : points.size = tail.length + 1 := by rw [← Array.length_toList, hp]; rfl
      have nbound : n < tail.length := by omega
      have read (j : Nat) (d : Cell) : points.getD j d = (first :: tail).getD j d := by
        rw [← hp]
        simp [List.getD_eq_getElem?_getD]
      have prev : points.getD (n + 1 - 1) (0, 0) = (first :: tail).getD n first := by
        rw [show n + 1 - 1 = n by omega, read]
        rw [← List.getElem_eq_getD (h := by simp; omega) (0, 0),
          ← List.getElem_eq_getD (h := by simp; omega) first]
      have curr : points.getD (n + 1) (0, 0) = tail.getD n first := by
        rw [read, List.getD_cons_succ]
        rw [← List.getElem_eq_getD (h := nbound) (0, 0), ← List.getElem_eq_getD (h := nbound) first]
      have next : points.getD ((n + 1 + 1) % points.size) (0, 0) = tail.getD (n + 1) first := by
        by_cases last : n + 1 = tail.length
        · have wrap : (n + 1 + 1) % points.size = 0 := by
            rw [show n + 1 + 1 = points.size by omega, Nat.mod_self]
          rw [wrap, read, List.getD_cons_zero, List.getD_eq_getElem?_getD, last]
          simp
        · have inside : n + 1 < tail.length := by omega
          rw [Nat.mod_eq_of_lt (by omega), read, List.getD_cons_succ]
          rw [← List.getElem_eq_getD (h := inside) (0, 0), ← List.getElem_eq_getD (h := inside) first]
      rw [prev, curr, next] at replacePair
      simpa [contourCrossings, hp] using erase_crossings_from row first n first tail nbound replacePair

private theorem diagonalize_properties (fuel i : Nat) (points : Array Cell) (row : Int) :
    (0 < i → contourCrossings row (diagonalize fuel i points).toList = contourCrossings row points.toList) ∧
      (∀ extra : Nat, 2 * points.size - i ≤ fuel → diagonalize (fuel + extra) i points = diagonalize fuel i points) := by
  induction fuel generalizing i points with
  | zero =>
    refine ⟨fun _ => rfl, ?_⟩
    intro extra enough
    have done : i ≥ points.size := by omega
    cases extra <;> simp [diagonalize, done]
  | succ fuel ih =>
    by_cases stop : (decide (i ≥ points.size) || decide (points.size ≤ 2)) = true
    · constructor
      · intro _
        simp only [diagonalize, ite_eq_left stop]
      · intro extra _
        rw [show fuel + 1 + extra = fuel + extra + 1 by omega]
        simp only [diagonalize, ite_eq_left stop]
    · have bound : i < points.size := by
        simp only [Bool.or_eq_true, decide_eq_true_eq] at stop
        omega
      by_cases skip : (!bottomCorner (points.getD (i - 1) (0, 0)) (points.getD i (0, 0))
        (points.getD ((i + 1) % points.size) (0, 0))) = true
      · constructor
        · intro positive
          simp only [diagonalize, ite_eq_right stop, ite_eq_left skip]
          exact (ih (i + 1) points).1 (by omega)
        · intro extra enough
          rw [show fuel + 1 + extra = fuel + extra + 1 by omega]
          simp only [diagonalize, ite_eq_right stop, ite_eq_left skip]
          exact (ih (i + 1) points).2 extra (by omega)
      · have corner : bottomCorner (points.getD (i - 1) (0, 0)) (points.getD i (0, 0))
            (points.getD ((i + 1) % points.size) (0, 0)) = true := by
          simpa using skip
        let shorter := points.eraseIdxIfInBounds i
        have size : shorter.size = points.size - 1 := by
          dsimp [shorter]
          rw [← Array.eraseIdx_eq_eraseIdxIfInBounds bound, Array.size_eraseIdx]
        let a := shorter.getD (i - 2) (0, 0)
        let q := shorter.getD (i - 1) (0, 0)
        let b := shorter.getD (i % shorter.size) (0, 0)
        let same := sameDirection (q.1 - a.1, q.2 - a.2) (b.1 - q.1, b.2 - q.2)
        have advance (n : Nat) :
            diagonalize (n + 1) i points = if (decide (i ≥ 3) && same) = true then
              diagonalize n (i - 1) (shorter.eraseIdxIfInBounds (i - 1))
            else diagonalize n i shorter := by
          simp only [diagonalize, ite_eq_right stop, ite_eq_right skip]
          rfl
        constructor
        · intro positive
          rw [advance]
          have eraseCorner := erase_contour_crossings row points i positive bound
            (bottom_corner_preserves_crossings _ _ _ row corner)
          by_cases merge : (decide (i ≥ 3) && same) = true
          · rw [ite_eq_left merge]
            simp only [Bool.and_eq_true, decide_eq_true_eq] at merge
            have atLeast := merge.1
            have left : i - 1 - 1 = i - 2 := by omega
            have right : i - 1 + 1 = i := by omega
            have eraseMerge := erase_contour_crossings row shorter (i - 1) (by omega) (by omega)
              (by simpa only [left, right, edgeCrossing] using same_direction_preserves_crossings a q b row merge.2)
            exact ((ih _ _).1 (by omega)).trans (eraseMerge.trans eraseCorner)
          · rw [ite_eq_right merge]
            exact ((ih i shorter).1 positive).trans eraseCorner
        · intro extra enough
          rw [show fuel + 1 + extra = fuel + extra + 1 by omega, advance, advance]
          by_cases merge : (decide (i ≥ 3) && same) = true
          · simp only [ite_eq_left merge]
            simp only [Bool.and_eq_true, decide_eq_true_eq] at merge
            have atLeast := merge.1
            have inShorter : i - 1 < shorter.size := by omega
            have sizeAgain : (shorter.eraseIdxIfInBounds (i - 1)).size = shorter.size - 1 := by
              rw [← Array.eraseIdx_eq_eraseIdxIfInBounds inShorter, Array.size_eraseIdx]
            exact (ih (i - 1) _).2 extra (by omega)
          · simp only [ite_eq_right merge]
            exact (ih i shorter).2 extra (by omega)

/-- The complete diagonalization walk preserves every signed crossing in contour order. -/
theorem diagonalize_preserves_crossings (fuel i : Nat) (points : Array Cell) (row : Int)
    (positive : 0 < i) :
    contourCrossings row (diagonalize fuel i points).toList = contourCrossings row points.toList :=
  (diagonalize_properties fuel i points row).1 positive

/-- The rank 2 * size - i bounds the remaining walk. Extra fuel has no effect. -/
theorem diagonalize_fuel_stable (fuel extra i : Nat) (points : Array Cell)
    (enough : 2 * points.size - i ≤ fuel) :
    diagonalize (fuel + extra) i points = diagonalize fuel i points :=
  (diagonalize_properties fuel i points 0).2 extra enough

private theorem crossings_from_append_chunk (row : Int) (start point finish : Cell)
    (middle suffix : List Cell) :
    crossingsFrom row finish start (middle ++ point :: suffix) =
      crossingsFrom row point start middle ++ crossingsFrom row finish point suffix := by
  induction middle generalizing start with
  | nil => rfl
  | cons a rest ih =>
    simp only [List.cons_append, crossingsFrom, ih, List.append_assoc]

private theorem crossings_from_split_repeat (row : Int) (start point finish : Cell)
    (before middle suffix : List Cell) :
    (crossingsFrom row finish start (before ++ point :: middle ++ point :: suffix)).Perm
      (crossingsFrom row finish start (before ++ point :: suffix) ++ contourCrossings row (point :: middle)) := by
  induction before generalizing start with
  | nil =>
    simp only [List.nil_append, List.cons_append, crossingsFrom, contourCrossings, List.append_assoc]
    rw [crossings_from_append_chunk]
    exact List.Perm.append_left _ (List.perm_append_comm)
  | cons a rest ih =>
    simpa only [List.cons_append, crossingsFrom, List.append_assoc] using
      List.Perm.append_left (edgeCrossing row start a) (ih a)

private theorem splitting_at_repeat_preserves_crossing_multiplicity (row : Int) (point : Cell)
    (before middle suffix : List Cell) :
    (contourCrossings row (before ++ point :: middle ++ point :: suffix)).Perm
      (contourCrossings row (before ++ point :: suffix) ++ contourCrossings row (point :: middle)) := by
  cases before with
  | nil =>
    simp only [List.nil_append, List.cons_append, contourCrossings]
    rw [crossings_from_append_chunk]
    exact List.perm_append_comm
  | cons a rest =>
    simpa only [List.cons_append, contourCrossings] using crossings_from_split_repeat row a point a rest middle suffix

private theorem splitting_at_repeat_indices (row : Int) (contour : List Cell) (begin end_ : Nat) (point : Cell)
    (before : begin < end_) (first : contour[begin]? = some point) (second : contour[end_]? = some point) :
    (contourCrossings row contour).Perm
      (contourCrossings row (contour.take begin ++ contour.drop end_) ++
        contourCrossings row ((contour.drop begin).take (end_ - begin))) := by
  let middle := (contour.drop (begin + 1)).take (end_ - (begin + 1))
  let suffix := contour.drop (end_ + 1)
  have firstDrop : contour.drop begin = point :: contour.drop (begin + 1) := by
    rw [List.drop_eq_getElem?_toList_append, first]
    rfl
  have secondDrop : contour.drop end_ = point :: suffix := by
    rw [List.drop_eq_getElem?_toList_append, second]
    rfl
  have cut : begin + 1 + (end_ - (begin + 1)) = end_ := by omega
  have remaining : contour.drop (begin + 1) = middle ++ contour.drop end_ := by
    simpa only [middle, List.drop_drop, cut] using
      (List.take_append_drop (end_ - (begin + 1)) (contour.drop (begin + 1))).symm
  have complete : contour = contour.take begin ++ point :: middle ++ point :: suffix := by
    calc
      contour = contour.take begin ++ contour.drop begin := (List.take_append_drop _ _).symm
      _ = _ := by simp only [firstDrop, remaining, secondDrop, List.append_assoc, List.cons_append]
  have len : end_ - begin = end_ - (begin + 1) + 1 := by omega
  have inner : (contour.drop begin).take (end_ - begin) = point :: middle := by
    rw [firstDrop, len]
    rfl
  rw [inner, secondDrop]
  have split := splitting_at_repeat_preserves_crossing_multiplicity row point (contour.take begin) middle suffix
  rwa [← complete] at split

private theorem splitting_touching_properties (fuel : Nat) (contour : List Cell) (row : Int) :
    (contourCrossings row contour).Perm ((splitTouchingHoles fuel contour).flatMap (contourCrossings row)) ∧
      (∀ extra : Nat, contour.length ≤ fuel → splitTouchingHoles (fuel + extra) contour = splitTouchingHoles fuel contour) := by
  induction fuel generalizing contour with
  | zero =>
    refine ⟨by simp [splitTouchingHoles], ?_⟩
    intro extra enough
    have empty : contour = [] := List.length_eq_zero_iff.mp (by omega)
    subst contour
    cases extra <;> simp [splitTouchingHoles, signedArea]
  | succ n ih =>
    rcases split_touching_step contour with stop | ⟨begin, end_, point, before, first, second, houter, hinner, cut⟩
    · refine ⟨by simp [stop n], ?_⟩
      intro extra _
      rw [show n + 1 + extra = n + extra + 1 by omega, stop, stop]
    · constructor
      · have split := splitting_at_repeat_indices row contour begin end_ point before first second
        rw [cut, List.flatMap_append]
        exact split.trans ((ih _).1.append (ih _).1)
      · intro extra enough
        rw [show n + 1 + extra = n + extra + 1 by omega, cut, cut]
        rw [(ih _).2 extra (by omega), (ih _).2 extra (by omega)]

/-- Splitting a loop at a shared vertex preserves every signed crossing with
its multiplicity, including when the two resulting loops are reordered. -/
theorem splitting_touching_loops_preserves_crossings (fuel : Nat) (contour : List Cell) (row : Int) :
    (contourCrossings row contour).Perm ((splitTouchingHoles fuel contour).flatMap (contourCrossings row)) :=
  (splitting_touching_properties fuel contour row).1

/-- The length used by RegionToPath is enough fuel for all recursive splits. -/
theorem splitting_touching_loops_fuel_stable (fuel extra : Nat) (contour : List Cell)
    (enough : contour.length ≤ fuel) :
    splitTouchingHoles (fuel + extra) contour = splitTouchingHoles fuel contour :=
  (splitting_touching_properties fuel contour 0).2 extra enough

private def flipCrossing (p : Int × Int) : Int × Int := (p.1, -p.2)

private theorem edge_crossing_reversed (row : Int) (a b : Cell) :
    edgeCrossing row b a = (edgeCrossing row a b).map flipCrossing := by
  rcases a with ⟨ax, ay⟩
  rcases b with ⟨bx, by_⟩
  unfold edgeCrossing
  by_cases rising : ay < by_
  · have forward := Raster.pixel_grid_crossing_exact ax ay (bx - ax) (by_ - ay) row false (by omega)
    have reverse := Raster.pixel_grid_crossing_exact ax ay (bx - ax) (by_ - ay) row true (by omega)
    have hx : ax + (bx - ax) = bx := by omega
    have hy : ay + (by_ - ay) = by_ := by omega
    simp [hx, hy] at forward reverse
    rw [forward, reverse]
    split <;> simp [flipCrossing]
  · by_cases level : ay = by_
    · subst by_
      simp [Raster.pixel_grid_crossing_horizontal]
    · have reverse := Raster.pixel_grid_crossing_exact bx by_ (ax - bx) (ay - by_) row false (by omega)
      have forward := Raster.pixel_grid_crossing_exact bx by_ (ax - bx) (ay - by_) row true (by omega)
      have hx : bx + (ax - bx) = ax := by omega
      have hy : by_ + (ay - by_) = ay := by omega
      simp [hx, hy] at forward reverse
      rw [forward, reverse]
      split <;> simp [flipCrossing]

private theorem crossings_from_reversed (row : Int) (start finish : Cell) (middle : List Cell) :
    crossingsFrom row start finish middle.reverse =
      ((crossingsFrom row finish start middle).reverse).map flipCrossing := by
  induction middle generalizing start with
  | nil =>
    simp only [List.reverse_nil, crossingsFrom]
    have one : (edgeCrossing row start finish).reverse = edgeCrossing row start finish := by
      unfold edgeCrossing
      cases Raster.pixelGridCrossing start finish row <;> rfl
    rw [one, edge_crossing_reversed]
  | cons x rest ih =>
    simp only [List.reverse_cons, crossingsFrom, List.reverse_append, List.map_append]
    rw [crossings_from_append_chunk, ih, crossingsFrom, edge_crossing_reversed row start x]
    have one : (edgeCrossing row start x).reverse = edgeCrossing row start x := by
      unfold edgeCrossing
      cases Raster.pixelGridCrossing start x row <;> rfl
    rw [one]

theorem rotating_contour_preserves_crossing_multiplicity (row : Int) (before after : List Cell) :
    (contourCrossings row (before ++ after)).Perm (contourCrossings row (after ++ before)) := by
  cases before with
  | nil => simp
  | cons a front =>
    cases after with
    | nil => simp
    | cons b tail =>
      simp only [List.cons_append, contourCrossings]
      rw [crossings_from_append_chunk, crossings_from_append_chunk]
      exact List.perm_append_comm

theorem reversing_contour_reverses_winding (row : Int) (contour : List Cell) :
    (contourCrossings row contour.reverse).Perm ((contourCrossings row contour).map flipCrossing) := by
  cases contour with
  | nil => simp [contourCrossings]
  | cons a tail =>
    simp only [List.reverse_cons]
    apply (rotating_contour_preserves_crossing_multiplicity row tail.reverse [a]).trans
    simp only [List.cons_append, List.nil_append, contourCrossings]
    rw [crossings_from_reversed]
    exact (List.reverse_perm _).map _


theorem outline_crossings (corners : List Cell) (reverseOuter : Bool) (row : Int) :
    (contourCrossings row (outline corners reverseOuter)).Perm
      (if signedArea corners ≤ 0 ∧ reverseOuter = true then
        (contourCrossings row corners).map flipCrossing else contourCrossings row corners) := by
  let oriented := if signedArea corners > 0 then corners.reverse else corners
  let begin := oriented.idxOf (topLeft oriented)
  let ordered := oriented.drop begin ++ oriented.take begin
  let path := (diagonalize (2 * ordered.length) 1 ordered.toArray).toList
  have rotate : (contourCrossings row ordered).Perm (contourCrossings row oriented) := by
    have perm := rotating_contour_preserves_crossing_multiplicity row (oriented.take begin) (oriented.drop begin)
    rw [List.take_append_drop] at perm
    exact perm.symm
  have diag : contourCrossings row path = contourCrossings row ordered := by
    simpa [path] using diagonalize_preserves_crossings (2 * ordered.length) 1 ordered.toArray row (by decide)
  have base : (contourCrossings row path).Perm (contourCrossings row oriented) :=
    (diag ▸ rotate)
  by_cases hole : 0 < signedArea corners
  · have outEq : outline corners reverseOuter = path.reverse := by
      simp [outline, path, ordered, begin, oriented, hole]
    have notOuter : ¬(signedArea corners ≤ 0 ∧ reverseOuter = true) := by omega
    rw [outEq, ite_eq_right notOuter]
    have flipped : (contourCrossings row oriented).Perm ((contourCrossings row corners).map flipCrossing) := by
      simpa [oriented, hole] using reversing_contour_reverses_winding row corners
    have total := (reversing_contour_reverses_winding row path).trans ((base.trans flipped).map flipCrossing)
    simpa [List.map_map, Function.comp_def, flipCrossing] using total
  · have baseOrig : (contourCrossings row path).Perm (contourCrossings row corners) := by
      simpa [oriented, hole] using base
    have nonpos : signedArea corners ≤ 0 := by omega
    cases reverseOuter
    · have outEq : outline corners false = path := by
        simp [outline, path, ordered, begin, oriented, hole]
      simpa [outEq] using baseOrig
    · have outEq : outline corners true = path.reverse := by
        simp [outline, path, ordered, begin, oriented, hole]
      rw [outEq]
      simpa [nonpos] using (reversing_contour_reverses_winding row path).trans (baseOrig.map flipCrossing)

/-- Rasterizing RegionToPath's output also preserves every possible 2×2 intersection,
including the diagonal contacts. An exterior border checks for extra pixels. -/
theorem two_by_two_regions_round_trip :
    ((List.range 16).all fun bits =>
      let mask : Mask := ⟨(0, 0), 2, 2, bits⟩
      match insetRegion mask ⟨(0, 0), 2, 2, 15⟩ with
      | none => false
      | some contours =>
        let shifted := contours.map (·.map fun (x, y) => (16 * (x + 1), 16 * (y + 1)))
        let cover := Raster.rasterize shifted true none 4 4
        (List.range 16).all fun i =>
          (cover.getD i 0 != 0) == mask.has ((i % 4 : Nat) - (1 : Int), (i / 4 : Nat) - (1 : Int))) = true := by
  decide +kernel

/-- The measured unit-width dashed square has one concave contour under flat dash caps. -/
theorem flat_dashed_square :
    dashedInsetOutline 64 false examplePen ⟨1, 0, 0, []⟩ identity 0x3e800000 false square =
    some [0, 0, 0, 0, 1, 0, 0x40c00000, 1, 0x40c00000, 0x40c00000,
      1, 0x40c00000, 0x40800000, 1, 0x40000000, 0x40800000, 1, 0x40000000, 0x40000000,
      1, 0x40c00000, 0x40000000, 0x81, 0x40c00000, 0] := by
  decide +kernel

theorem round_dashed_square :
    dashedInsetOutline 64 false examplePen ⟨1, 2, 0, []⟩ identity 0x3e800000 false square =
    some [0, 0, 0, 0, 1, 0, 0x40a00000, 1, 0x3f800000, 0x40a00000,
      1, 0x40c00000, 0x40c00000, 1, 0x40c00000, 0x40800000, 1, 0x40000000, 0x40800000,
      0x81, 0x40000000, 0, 0, 0x40c00000, 0, 1, 0x40c00000, 0x40400000,
      1, 0x40800000, 0x40000000, 1, 0x40400000, 0x3f800000, 129, 0x40800000, 0] := by
  decide +kernel

theorem triangular_dashed_square :
    dashedInsetOutline 64 false examplePen ⟨1, 3, 0, []⟩ identity 0x3e800000 false square =
    some [0, 0, 0, 0, 1, 0, 0x40800000, 1, 0x40000000, 0x40800000,
      0x81, 0x40000000, 0, 0, 0x40800000, 0, 1, 0x40800000, 0x40000000,
      1, 0x40c00000, 0x40000000, 129, 0x40c00000, 0, 0, 0x40000000, 0x40800000,
      1, 0x40000000, 0x40c00000, 1, 0x40c00000, 0x40c00000, 129, 0x40c00000, 0x40800000] := by
  decide +kernel

def mirrors : List Mirror := [
  ⟨"gp.inset-coverage", fun
    | rows :: w :: h :: fill :: d :: rest => do
      let (dash, rest) ← dashArgs rest
      let (pen, m, _, path) ← routeArgs rest
      let rows ← if rows = 0 then pure none else some <$> nat rows
      insetStrokeCoverage 8192 (d != 0) pen dash m (fill != 0) path rows (← nat w) (← nat h)
    | _ => none⟩,
  ⟨"gp.inset-path", fun
    | d :: fill :: rest => do
      let (pen, m, flatness, path) ← routeArgs rest
      insetOutline (d != 0) pen m flatness (fill != 0) path
    | _ => none⟩,
  ⟨"gp.inset-dashed", fun
    | fill :: d :: rest => do
      let (dash, rest) ← dashArgs rest
      let (pen, m, flatness, path) ← routeArgs rest
      dashedInsetOutline 8192 (d != 0) pen dash m flatness (fill != 0) path
    | _ => none⟩
]

private def advance (p dir : Cell) (steps : Nat) : Cell :=
  (p.1 + (steps : Int) * dir.1, p.2 + (steps : Int) * dir.2)

private theorem idle (row : Int) (p : Cell) : edgeCrossing row p p = [] := by
  rcases p with ⟨x, y⟩
  simp [edgeCrossing, Raster.pixel_grid_crossing_horizontal]

private theorem advance_zero (p dir : Cell) : advance p dir 0 = p := by
  rcases p with ⟨x, y⟩
  simp [advance]

private theorem advance_next (p dir : Cell) (steps : Nat) :
    advance p dir (steps + 1) =
      ((advance p dir steps).1 + dir.1, (advance p dir steps).2 + dir.2) := by
  simp [advance, Int.add_mul, Int.add_assoc]

private theorem two_straight_runs (row : Int) (p dir : Cell) (a b : Nat) :
    edgeCrossing row p (advance (advance p dir a) dir b) =
      edgeCrossing row p (advance p dir a) ++
        edgeCrossing row (advance p dir a) (advance (advance p dir a) dir b) := by
  by_cases za : a = 0
  · simp [za, advance_zero, idle]
  by_cases zb : b = 0
  · simp [zb, advance_zero, idle]
  by_cases stationary : dir = (0, 0)
  · subst dir
    rcases p with ⟨x, y⟩
    simp [advance, idle]
  have positive : 0 < (a : Int) * (b : Int) := Int.mul_pos (by omega) (by omega)
  apply same_direction_preserves_crossings
  rcases p with ⟨x, y⟩
  rcases dir with ⟨u, v⟩
  have dx : x + (a : Int) * u - x = (a : Int) * u := by omega
  have dy : y + (a : Int) * v - y = (a : Int) * v := by omega
  have ux : x + (a : Int) * u + (b : Int) * u - (x + (a : Int) * u) = (b : Int) * u := by omega
  have vy : y + (a : Int) * v + (b : Int) * v - (y + (a : Int) * v) = (b : Int) * v := by omega
  simp only [advance, dx, dy, ux, vy]
  have square : 0 < u * u + v * v := by
    have hu : 0 ≤ u * u := by simpa [Int.pow_succ] using Int.sq_nonneg u
    have hv : 0 ≤ v * v := by simpa [Int.pow_succ] using Int.sq_nonneg v
    by_cases uz : u = 0
    · have vz : v ≠ 0 := fun h => stationary (by simp [uz, h])
      have pos := Int.mul_ne_zero vz vz
      omega
    · have pos := Int.mul_ne_zero uz uz
      omega
  have regroup (q r : Int) : (↑a * q) * (↑b * r) = (↑a * ↑b) * (q * r) := by ac_rfl
  have cross : (↑a * u) * (↑b * v) = (↑b * u) * (↑a * v) := by ac_rfl
  have dot : 0 < (↑a * u) * (↑b * u) + (↑a * v) * (↑b * v) := by
    rw [regroup u u, regroup v v, ← Int.mul_add]
    exact Int.mul_pos positive square
  simp [sameDirection, cross, dot]

private theorem straight_run_crossings (row : Int) (p dir : Cell) (steps : Nat) :
    edgeCrossing row p (advance p dir (steps + 1)) =
      edgeCrossing row p (advance p dir steps) ++
        edgeCrossing row (advance p dir steps) (advance p dir (steps + 1)) := by
  have chained : advance (advance p dir steps) dir 1 = advance p dir (steps + 1) := by
    simp [advance, Int.add_mul, Int.add_assoc]
  simpa only [chained] using two_straight_runs row p dir steps 1

private def unitCrossingAt (row : Int) (edge : Edge) : List (Int × Int) :=
  edgeCrossing row edge.1 (advance edge.1 edge.2 1)

private def unitCrossings (row : Int) (edges : List Edge) : List (Int × Int) :=
  edges.flatMap (unitCrossingAt row)


private theorem walk_crossings_with_start (row : Int) (start firstDir : Cell)
    (current : Edge) (corners : List Cell) (walked : List Edge) (out : List Cell)
    (walk : TraceWalk start firstDir current corners walked out)
    (anchor : Cell) (steps : Nat) (atPos : advance anchor current.2 steps = current.1) :
    ∃ suffix : List Cell, out = corners.reverse ++ suffix ∧
      crossingsFrom row start anchor suffix =
        edgeCrossing row anchor current.1 ++ unitCrossings row walked := by
  induction walk generalizing anchor steps with
  | close pos dir corners arrived =>
    have endpoint : advance anchor dir (steps + 1) = start := by
      rw [advance_next]
      simpa [atPos] using arrived
    have segment := straight_run_crossings row anchor dir steps
    rw [endpoint, atPos] at segment
    have last : advance pos dir 1 = start := by
      simpa [advance] using arrived
    by_cases same : firstDir = dir
    · refine ⟨[], by simp [same], ?_⟩
      simpa [crossingsFrom, unitCrossings, unitCrossingAt, last] using segment
    · refine ⟨[start], by simp [same], ?_⟩
      simpa [crossingsFrom, unitCrossings, unitCrossingAt, last, idle] using segment
  | @step pos dir nextDir corners walked out next arrived continues walk ih =>
    have endpoint : advance anchor dir (steps + 1) = next := by
      rw [advance_next]
      simpa [atPos] using arrived
    have segment := straight_run_crossings row anchor dir steps
    rw [endpoint, atPos] at segment
    have hop : advance pos dir 1 = next := by simpa [advance] using arrived
    by_cases same : nextDir = dir
    · have advanced : advance anchor nextDir (steps + 1) = next := by simpa [same] using endpoint
      obtain ⟨suffix, hOut, hCrossings⟩ := ih anchor (steps + 1) advanced
      refine ⟨suffix, ?_, ?_⟩
      · simpa [same] using hOut
      · simpa [segment, unitCrossings, unitCrossingAt, hop, List.append_assoc] using hCrossings
    · obtain ⟨suffix, hOut, hCrossings⟩ := ih next 0 (advance_zero next nextDir)
      refine ⟨next :: suffix, ?_, ?_⟩
      · simpa [same] using hOut
      · simp [crossingsFrom, hCrossings, idle, ← List.append_assoc, ← segment, unitCrossings, unitCrossingAt, hop]

private theorem turn_connections (start firstDir : Cell)
    (current : Edge) (corners : List Cell) (walked : List Edge) (out : List Cell)
    (walk : TraceWalk start firstDir current corners walked out)
    (anchor : Cell) (steps : Nat) (atPos : advance anchor current.2 steps = current.1) :
    ∃ suffix : List Cell, out = corners.reverse ++ suffix ∧
      (∃ a : Nat, suffix.head?.getD start = advance anchor current.2 (steps + a)) ∧
      (∃ b : Nat, advance (suffix.getLast?.getD anchor) firstDir b = start) := by
  induction walk generalizing anchor steps with
  | close pos dir corners arrived =>
    have endpoint : advance anchor dir (steps + 1) = start := by
      rw [advance_next]
      simpa [atPos] using arrived
    by_cases same : firstDir = dir
    · refine ⟨[], by simp [same], ⟨1, ?_⟩, ⟨steps + 1, ?_⟩⟩
      · simpa using endpoint.symm
      · simpa [same] using endpoint
    · refine ⟨[start], by simp [same], ⟨1, ?_⟩, ⟨0, ?_⟩⟩
      · simpa using endpoint.symm
      · simp [advance_zero]
  | @step pos dir nextDir corners walked out next arrived continues walk ih =>
    have endpoint : advance anchor dir (steps + 1) = next := by
      rw [advance_next]
      simpa [atPos] using arrived
    by_cases same : nextDir = dir
    · have advanced : advance anchor nextDir (steps + 1) = next := by simpa [same] using endpoint
      obtain ⟨suffix, hOut, ⟨a, enters⟩, leaves⟩ := ih anchor (steps + 1) advanced
      exact ⟨suffix, by simpa [same] using hOut, ⟨1 + a, by simpa [same, Nat.add_assoc] using enters⟩, leaves⟩
    · obtain ⟨suffix, hOut, _, ⟨b, leaves⟩⟩ := ih next 0 (advance_zero next nextDir)
      refine ⟨next :: suffix, by simpa [same] using hOut, ⟨1, ?_⟩, ⟨b, ?_⟩⟩
      · simpa using endpoint.symm
      · simpa only [List.getLast?_cons, Option.getD_some] using leaves

private theorem path_crossings_end (row : Int) (start finish : Cell) (tail : List Cell) :
    crossingsFrom row finish start tail =
      crossingsFrom row (tail.getLast?.getD start) start tail ++
        edgeCrossing row (tail.getLast?.getD start) finish := by
  induction tail generalizing start with
  | nil => simp [crossingsFrom, idle]
  | cons x xs ih =>
    have last : (x :: xs).getLast?.getD start = xs.getLast?.getD x := by
      simp only [List.getLast?_cons, Option.getD_some]
    simp only [crossingsFrom, last, List.append_assoc]
    rw [← ih]

/-- Recording only turns preserves every crossing of the unit walk,
including when its initial edge starts inside the closing straight segment. -/
theorem contour_walk_crossings (row : Int) (corners : List Cell) (walked : List Edge)
    (walk : ContourWalk corners walked) :
    (contourCrossings row corners).Perm (unitCrossings row walked) := by
  cases walked with
  | nil => cases walk
  | cons first rest =>
    rcases first with ⟨start, dir⟩
    have traced : TraceWalk start dir (start, dir) [] ((start, dir) :: rest) corners := walk
    obtain ⟨suffix, hSuffix, connects, closure⟩ := turn_connections start dir (start, dir)
      [] ((start, dir) :: rest) corners traced start 0 (advance_zero start dir)
    obtain ⟨turns, out, crossings⟩ := walk_crossings_with_start row start dir (start, dir) []
      ((start, dir) :: rest) _ traced start 0 (advance_zero start dir)
    simp only [List.reverse_nil, List.nil_append] at out hSuffix
    have equal : suffix = turns := hSuffix.symm.trans out
    subst turns
    subst corners
    simp only [idle, List.nil_append] at crossings
    rw [← crossings]
    cases suffix with
    | nil => simp [contourCrossings, crossingsFrom, idle]
    | cons first tail =>
      obtain ⟨a, enters⟩ := connects
      obtain ⟨b, leaves⟩ := closure
      let last := tail.getLast?.getD first
      have enter : first = advance start dir a := by simpa using enters
      have leave : advance last dir b = start := by
        simpa [last, List.getLast?_cons] using leaves
      have seam := two_straight_runs row last dir b a
      rw [leave, ← enter] at seam
      change (crossingsFrom row first first tail).Perm
        (edgeCrossing row start first ++ crossingsFrom row start first tail)
      rw [path_crossings_end row first first tail, path_crossings_end row first start tail]
      change (crossingsFrom row last first tail ++ edgeCrossing row last first).Perm
        (edgeCrossing row start first ++ (crossingsFrom row last first tail ++ edgeCrossing row last start))
      rw [seam, ← List.append_assoc]
      exact List.perm_append_comm


private theorem corresponding_walk_crossings (row : Int) (corners : List (List Cell))
    (walks : List (List Edge)) (corresponds : ContourWalks corners walks) :
    (corners.flatMap (contourCrossings row)).Perm (unitCrossings row walks.flatten) := by
  induction corresponds with
  | nil => exact .nil
  | @cons contour walk contours walks first later ih =>
    simp only [List.flatMap_cons, List.flatten_cons, unitCrossings, List.flatMap_append] at ih ⊢
    exact (contour_walk_crossings row contour walk first).append ih

/-- Compressing all the traced walks into corners preserves the directed
crossings of the intersection boundary with multiplicity. -/
theorem intersection_contours_preserve_crossings (own whole : Mask) (row : Int)
    (contours : List (List Cell))
    (found : loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some contours) :
    (contours.flatMap (contourCrossings row)).Perm (unitCrossings row (boundary (intersection own whole))) := by
  obtain ⟨walks, corresponds, partition⟩ := intersection_boundary_walks own whole contours found
  exact (corresponding_walk_crossings row contours walks corresponds).trans
    (partition.symm.flatMap_right _)


private theorem vertical_unit_crossing (x y row : Int) (reverse : Bool) :
    edgeCrossing row (if reverse then (x, y + 1) else (x, y))
      (if reverse then (x, y) else (x, y + 1)) =
    if row = y then [(x, if reverse then -1 else 1)] else [] := by
  have active : y ≤ row ∧ row < y + 1 ↔ row = y := by omega
  have exactCrossing := Raster.pixel_grid_crossing_exact x y 0 1 row reverse (by decide)
  cases reverse <;> simp only [edgeCrossing, Bool.false_eq_true, ↓reduceIte, Int.add_zero,
    Int.zero_mul, active] at exactCrossing ⊢ <;>
    rw [exactCrossing] <;> split <;> simp

private theorem unit_crossing_count (x row : Int) (reverse : Bool) (edge : Edge)
    (cardinal : edge.2 = (0, 1) ∨ edge.2 = (1, 0) ∨ edge.2 = (0, -1) ∨ edge.2 = (-1, 0)) :
    (unitCrossingAt row edge).count (x, if reverse then -1 else 1) =
      if edge = ((x, if reverse then row + 1 else row), (0, if reverse then -1 else 1))
      then 1 else 0 := by
  rcases edge with ⟨⟨a, b⟩, dir⟩
  change dir = _ ∨ dir = _ ∨ dir = _ ∨ dir = _ at cardinal
  rcases cardinal with h | h | h | h <;> subst dir
  · simp only [unitCrossingAt, advance, Int.natCast_one, Int.one_mul, Int.add_zero]
    rw [show edgeCrossing row (a, b) (a, b + 1) = (if row = b then [(a, 1)] else [])
      from vertical_unit_crossing a b row false]
    by_cases atRow : row = b
    · subst b
      by_cases col : a = x <;> cases reverse <;> simp [col, Ne.symm]
    · cases reverse <;> simp [atRow, Ne.symm atRow]
  · have horizontal := Raster.pixel_grid_crossing_horizontal a (a + 1) b row
    cases reverse <;> simp [unitCrossingAt, advance, edgeCrossing, horizontal]
  · have back := vertical_unit_crossing a (b - 1) row true
    have top : b - 1 + 1 = b := by omega
    simp only [↓reduceIte, top] at back
    have bottom : b + -1 = b - 1 := by omega
    simp only [unitCrossingAt, advance, Int.natCast_one, Int.one_mul, Int.add_zero, bottom]
    rw [back]
    have sameRow : b = row + 1 ↔ row = b - 1 := by omega
    by_cases atRow : row = b - 1 <;> by_cases col : a = x <;> cases reverse <;>
      simp [atRow, sameRow, col, Ne.symm]
  · have horizontal := Raster.pixel_grid_crossing_horizontal a (a + -1) b row
    cases reverse <;> simp [unitCrossingAt, advance, edgeCrossing, horizontal]

private theorem traced_edge_counts (x row : Int) (reverse : Bool) (edges : List Edge)
    (allCardinal : ∀ e ∈ edges, e.2 = (0, 1) ∨ e.2 = (1, 0) ∨ e.2 = (0, -1) ∨ e.2 = (-1, 0)) :
    (unitCrossings row edges).count (x, if reverse then -1 else 1) =
      edges.count ((x, if reverse then row + 1 else row), (0, if reverse then -1 else 1)) := by
  induction edges with
  | nil => rfl
  | cons edge rest ih =>
    have single := unit_crossing_count x row reverse edge (allCardinal edge (by simp))
    have tail := ih (fun e mem => allCardinal e (List.mem_cons_of_mem _ mem))
    change (unitCrossingAt row edge ++ unitCrossings row rest).count _ = (edge :: rest).count _
    rw [List.count_append, single, tail]
    by_cases same : edge = ((x, if reverse then row + 1 else row), (0, if reverse then -1 else 1))
    · subst edge
      simp [Nat.add_comm]
    · simp [same]

/-- The signed crossing contribution at a column, counting multiplicity. -/
def crossingWinding (crossings : List (Int × Int)) (x : Int) : Int :=
  (crossings.count (x, 1) : Int) - (crossings.count (x, -1) : Int)

private theorem unit_winding_eq_boundary (cells : List Cell) (distinct : cells.Nodup) (x row : Int) :
    crossingWinding (unitCrossings row (boundary cells)) x = verticalWinding (boundary cells) x row := by
  have cardinal e mem := boundary_direction cells e mem
  have once (e : Edge) : ((boundary cells).count e : Int) =
      if (boundary cells).contains e then 1 else 0 := by
    by_cases mem : e ∈ boundary cells
    · simp [mem, (boundary_nodup cells distinct).count_of_mem mem]
    · simp [mem, List.count_eq_zero_of_not_mem mem]
  unfold crossingWinding verticalWinding
  have down := traced_edge_counts x row false (boundary cells) cardinal
  have up := traced_edge_counts x row true (boundary cells) cardinal
  simp only [Bool.false_eq_true, ↓reduceIte] at down up
  rw [down, up, once, once]

/-- The actual boundary trace always yields contours whose signed row crossings
recover the intersected pixels when accumulated from an exterior column. -/
theorem intersection_contours_recover_pixels (own whole : Mask) :
    ∃ contours,
      loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some contours ∧
      ∀ (x row : Int) (n : Nat), (x - 1, row) ∉ intersection own whole →
        ((List.range (n + 1)).foldl (fun winding (i : Nat) =>
          winding + crossingWinding (contours.flatMap (contourCrossings row)) (x + i)) 0) =
        (if own.has (x + n, row) && whole.has (x + n, row) then 1 else 0) := by
  obtain ⟨contours, found⟩ := intersection_boundary_traces own whole
  refine ⟨contours, found, ?_⟩
  intro x row n outside
  have perm := intersection_contours_preserve_crossings own whole row contours found
  have column (i : Nat) :
      crossingWinding (contours.flatMap (contourCrossings row)) (x + i) =
        verticalWinding (boundary (intersection own whole)) (x + i) row := by
    rw [crossingWinding, perm.count_eq, perm.count_eq, ← crossingWinding, unit_winding_eq_boundary]
    exact intersection_nodup own whole
  simpa only [column] using boundary_recovers_inset_cell own whole x row n outside
private def contourColumns (row : Int) (path : List Cell) : List Int :=
  (contourCrossings row path).map Prod.fst

private def contourColumnList (row : Int) (paths : List (List Cell)) : List Int :=
  paths.flatMap (contourColumns row)

private theorem outline_preserves_columns (path : List Cell) (reverseOuter : Bool) (row : Int) :
    (contourColumns row (outline path reverseOuter)).Perm (contourColumns row path) := by
  have reflected := (outline_crossings path reverseOuter row).map Prod.fst
  by_cases flipped : signedArea path ≤ 0 ∧ reverseOuter = true
  · rw [ite_eq_left flipped, List.map_map] at reflected
    exact reflected
  · simpa [flipped, contourColumns] using reflected

private theorem insert_row_order_perm (path : List Cell) (paths : List (List Cell)) :
    (insertByTopLeft path paths).Perm (path :: paths) := by
  induction paths with
  | nil => exact .refl _
  | cons head tail ih =>
    simp only [insertByTopLeft]
    split
    · exact .refl _
    · exact (ih.cons head).trans (.swap path head tail)

private theorem row_order_perm (pending acc : List (List Cell)) :
    (pending.foldl (fun current p => insertByTopLeft p current) acc).Perm (acc ++ pending) := by
  induction pending generalizing acc with
  | nil => simp
  | cons next pending ih =>
    simp only [List.foldl_cons]
    exact (ih _).trans (((insert_row_order_perm next acc).append_right pending).trans List.perm_middle.symm)

private theorem split_paths_preserve_columns (paths : List (List Cell)) (row : Int) :
    (contourColumnList row (paths.flatMap fun path => splitTouchingHoles path.length path)).Perm
      (contourColumnList row paths) := by
  induction paths with
  | nil => exact .nil
  | cons path tail ih =>
    have split := (splitting_touching_loops_preserves_crossings path.length path row).map Prod.fst
    have first : (contourColumnList row (splitTouchingHoles path.length path)).Perm (contourColumns row path) := by
      rw [List.map_flatMap] at split
      exact split.symm
    simp only [contourColumnList, List.flatMap_cons, List.flatMap_append] at ih first ⊢
    exact first.append ih

private theorem oriented_list_preserves_columns {α : Type} (key : List Cell → α) (orient : α → Bool)
    (paths : List (List Cell)) (row : Int) :
    (contourColumnList row ((paths.zip (paths.map key)).map
      fun (path, bounds) => outline path (orient bounds))).Perm (contourColumnList row paths) := by
  induction paths with
  | nil => exact .nil
  | cons head paths ih =>
    simp only [List.map_cons, List.zip_cons_cons, contourColumnList, List.flatMap_cons] at ih ⊢
    exact (outline_preserves_columns head (orient (key head)) row).append ih


private theorem finished_paths_preserve_columns {α : Type} (key : List Cell → α)
    (orient : List α → α → Bool) (paths : List (List Cell)) (row : Int) :
    let split := paths.flatMap fun path => splitTouchingHoles path.length path
    let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
    let bounds := ordered.map key
    (contourColumnList row ((ordered.zip bounds).map
      fun (path, own) => outline path (orient bounds own))).Perm (contourColumnList row paths) := by
  dsimp only
  let split := paths.flatMap fun path => splitTouchingHoles path.length path
  let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
  have sort : ordered.Perm split := by simpa [ordered] using row_order_perm split []
  exact (oriented_list_preserves_columns key (orient (ordered.map key)) ordered row).trans
    ((sort.flatMap_right _).trans (split_paths_preserve_columns paths row))

private theorem edge_grid_sign (a b : Cell) (row : Int) (event : Int × Int)
    (mem : event ∈ (Raster.pixelGridCrossing a b row).toList) : event.2 = 1 ∨ event.2 = -1 := by
  rcases a with ⟨ax, ay⟩
  rcases b with ⟨bx, by_⟩
  have dx : ax + (bx - ax) = bx := by omega
  have dy : ay + (by_ - ay) = by_ := by omega
  have backX : bx + (ax - bx) = ax := by omega
  have backY : by_ + (ay - by_) = ay := by omega
  rcases Int.lt_trichotomy ay by_ with down | same | up
  · have crossing := Raster.pixel_grid_crossing_exact ax ay (bx - ax) (by_ - ay) row false (by omega)
    simp only [Bool.false_eq_true, ↓reduceIte, dx, dy] at crossing
    rw [crossing] at mem
    split at mem <;> simp_all
  · subst by_
    simp [Raster.pixel_grid_crossing_horizontal] at mem
  · have crossing := Raster.pixel_grid_crossing_exact bx by_ (ax - bx) (ay - by_) row true (by omega)
    simp only [↓reduceIte, backX, backY] at crossing
    rw [crossing] at mem
    split at mem <;> simp_all

private theorem arrival_crossings_signs (row : Int) (finish start : Cell) (tail : List Cell)
    (event : Int × Int) (mem : event ∈ crossingsFrom row finish start tail) :
    event.2 = 1 ∨ event.2 = -1 := by
  induction tail generalizing start with
  | nil => exact edge_grid_sign start finish row event mem
  | cons next tail ih =>
    rw [crossingsFrom, List.mem_append] at mem
    exact mem.elim (edge_grid_sign start next row event) (ih next)

private theorem contour_crossing_signs (row : Int) (path : List Cell) (e : Int × Int)
    (mem : e ∈ contourCrossings row path) : e.2 = 1 ∨ e.2 = -1 := by
  cases path with
  | nil => simp [contourCrossings] at mem
  | cons first tail =>
    exact arrival_crossings_signs row first first tail e mem

private theorem column_count_splits_by_sign (x : Int) (events : List (Int × Int))
    (signs : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1) :
    (events.map Prod.fst).count x = events.count (x, 1) + events.count (x, -1) := by
  induction events with
  | nil => rfl
  | cons e tail ih =>
    rcases e with ⟨col, sign⟩
    have tailCount := ih (fun e h => signs e (List.mem_cons_of_mem _ h))
    have branch := signs (col, sign) (by simp)
    rcases branch with h | h <;> change sign = _ at h <;> subst sign <;>
      by_cases same : col = x <;> simp [same, tailCount, Nat.add_assoc, Nat.add_comm, Nat.add_left_comm]

private theorem column_count_parity (x : Int) (events : List (Int × Int))
    (signs : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1) :
    ((events.map Prod.fst).count x : Int) % 2 = crossingWinding events x % 2 := by
  rw [column_count_splits_by_sign x events signs]
  unfold crossingWinding
  simp only [Int.natCast_add]
  omega

private theorem foldl_crossing_parity (columns : List Nat) (unsigned signed : Nat → Int)
    (same : ∀ i, unsigned i % 2 = signed i % 2) (left right : Int)
    (starts : left % 2 = right % 2) :
    (columns.foldl (fun acc i => acc + unsigned i) left) % 2 =
      (columns.foldl (fun acc i => acc + signed i) right) % 2 := by
  induction columns generalizing left right with
  | nil => exact starts
  | cons i tail ih =>
    simp only [List.foldl_cons]
    apply ih
    rw [Int.add_emod, Int.add_emod right, starts, same]

private theorem finished_cols_recover_inset {α : Type} (key : List Cell → α)
    (orient : List α → α → Bool) (own whole : Mask) :
    ∃ raw,
      loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some raw ∧
      let split := raw.flatMap fun path => splitTouchingHoles path.length path
      let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
      let bounds := ordered.map key
      let paths := (ordered.zip bounds).map fun (path, own) => outline path (orient bounds own)
      ∀ (x row : Int) (n : Nat), (x - 1, row) ∉ intersection own whole →
        ((List.range (n + 1)).foldl (fun crossings (i : Nat) =>
          crossings + (contourColumnList row paths).count (x + i)) 0 : Int) % 2 =
        (if own.has (x + n, row) && whole.has (x + n, row) then 1 else 0) := by
  obtain ⟨raw, found, recovers⟩ := intersection_contours_recover_pixels own whole
  refine ⟨raw, found, ?_⟩
  dsimp only
  intro x row n outside
  have same := finished_paths_preserve_columns key orient raw row
  let events := raw.flatMap (contourCrossings row)
  have signed : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1 := by
    intro e mem
    obtain ⟨path, _, through⟩ := List.mem_flatMap.mp mem
    exact contour_crossing_signs row path e through
  have normalize : contourColumnList row raw = events.map Prod.fst := by
    unfold events contourColumnList
    rw [List.map_flatMap]
    rfl
  have column (i : Nat) :
      ((contourColumnList row raw).count (x + i) : Int) % 2 = crossingWinding events (x + i) % 2 := by
    rw [normalize]
    exact column_count_parity (x + i) events signed
  simp only [same.count_eq]
  rw [foldl_crossing_parity _ _ _ column 0 0 rfl, recovers x row n outside]
  split <;> decide


/-- Alternate coverage counts crossings through the target column, starting at
a column whose predecessor is exterior. -/
def alternateCoverage (paths : List (List Cell)) (x row : Int) (n : Nat) : Int :=
  ((List.range (n + 1)).foldl (fun winding (i : Nat) =>
    winding + (contourColumnList row paths).count (x + i)) 0 : Int) % 2

private theorem rectangle_vertical_crossing (x low high row : Int) (ordered : low < high) (reverse : Bool) :
    edgeCrossing row (if reverse then (x, high) else (x, low))
      (if reverse then (x, low) else (x, high)) =
      if low ≤ row ∧ row < high then [(x, if reverse then -1 else 1)] else [] := by
  have exactCrossing := Raster.pixel_grid_crossing_exact x low 0 (high - low) row reverse (by omega)
  have upper : low + (high - low) = high := by omega
  have fraction : (high - low - 1) / (high - low) = 0 :=
    Int.ediv_eq_zero_of_lt (by omega) (by omega)
  cases reverse <;> simp [upper, fraction] at exactCrossing <;>
    simp only [edgeCrossing, Bool.false_eq_true, ↓reduceIte, exactCrossing] <;> split <;> rfl

private theorem rectangle_crossing_columns (x0 x1 y0 y1 row : Int) (yOrder : y0 ≤ y1) :
    contourColumnList row [rectangleCorners ((x0, y0), (x1, y1))] =
      if y0 ≤ row ∧ row ≤ y1 then [x1 + 1, x0] else [] := by
  have right := rectangle_vertical_crossing (x1 + 1) y0 (y1 + 1) row (by omega) false
  have left := rectangle_vertical_crossing x0 y0 (y1 + 1) row (by omega) true
  have active : y0 ≤ row ∧ row < y1 + 1 ↔ y0 ≤ row ∧ row ≤ y1 := by omega
  simp only [Bool.false_eq_true, ↓reduceIte, active] at right left
  have horizontal (a b c : Int) : edgeCrossing row (a, c) (b, c) = [] := by
    simp [edgeCrossing, Raster.pixel_grid_crossing_horizontal]
  by_cases onRow : y0 ≤ row ∧ row ≤ y1 <;>
    simp [rectangleCorners, contourColumnList, contourColumns, contourCrossings, crossingsFrom,
      right, left, onRow, horizontal]

private theorem rectangle_alternate_recovers (bounds : Cell × Cell)
    (xOrder : bounds.1.1 ≤ bounds.2.1) (yOrder : bounds.1.2 ≤ bounds.2.2)
    (x row : Int) (n : Nat) (outside : ¬inRectangle bounds (x - 1, row)) :
    alternateCoverage [rectangleCorners bounds] x row n =
      if inRectangle bounds (x + n, row) then 1 else 0 := by
  rcases bounds with ⟨⟨x0, y0⟩, ⟨x1, y1⟩⟩
  change x0 ≤ x1 at xOrder
  change y0 ≤ y1 at yOrder
  let inside (col : Int) : Int := if inRectangle ((x0, y0), (x1, y1)) (col, row) then 1 else 0
  let events := contourColumnList row [rectangleCorners ((x0, y0), (x1, y1))]
  have step (col : Int) : (inside (col - 1) + (events.count col : Int)) % 2 = inside col := by
    unfold events
    rw [rectangle_crossing_columns x0 x1 y0 y1 row yOrder]
    by_cases onRow : y0 ≤ row ∧ row ≤ y1
    · have covers (c : Int) :
          inRectangle ((x0, y0), (x1, y1)) (c, row) ↔ x0 ≤ c ∧ c ≤ x1 := by
        simp [inRectangle, onRow.1, onRow.2]
      simp only [inside, covers, onRow]
      by_cases left : col = x0
      · subst col
        have upper : x1 + 1 ≠ x0 := by omega
        have earlier : ¬ (x0 ≤ x0 - 1 ∧ x0 - 1 ≤ x1) := by omega
        simp [upper, earlier, xOrder]
      · by_cases right : col = x1 + 1
        · subst col
          have upper : x0 ≠ x1 + 1 := by omega
          have later : ¬ (x0 ≤ x1 + 1 ∧ x1 + 1 ≤ x1) := by omega
          simp [upper, xOrder, later]
        · have stable : (x0 ≤ col - 1 ∧ col - 1 ≤ x1) ↔ x0 ≤ col ∧ col ≤ x1 := by omega
          simp [stable, Ne.symm left, Ne.symm right]
          split <;> decide
    · have reject (c : Int) : ¬inRectangle ((x0, y0), (x1, y1)) (c, row) := by
        intro h
        exact onRow ⟨h.2.2.1, h.2.2.2⟩
      simp [inside, onRow, reject]
  have fold (k : Nat) :
      ((List.range k).foldl (fun acc (i : Nat) => acc + (events.count (x + i) : Int)) 0) % 2 =
        inside (x + k - 1) := by
    induction k with
    | zero => simp [inside, outside]
    | succ k ih =>
      have col : x + (↑(k + 1) : Int) - 1 = x + k := by omega
      rw [List.range_succ, List.foldl_append, List.foldl_cons, List.foldl_nil, col, Int.add_emod, ih]
      have here := step (x + k)
      rw [Int.add_emod] at here
      have known (c : Int) : inside c % 2 = inside c := by
        unfold inside
        split <;> decide
      rw [known] at here
      exact here
  have last : x + (↑(n + 1) : Int) - 1 = x + n := by omega
  exact (fold (n + 1)).trans (by rw [last])

private theorem empty_contour_coverage (x row : Int) (n : Nat) :
    alternateCoverage [List.replicate 4 (0, 0)] x row n = 0 := by
  have columns : contourColumnList row [List.replicate 4 (0, 0)] = [] := by
    simp [List.replicate_succ, contourColumnList, contourColumns, contourCrossings, crossingsFrom, idle]
  unfold alternateCoverage
  rw [columns]
  simp only [List.count_nil, Int.natCast_zero, Int.add_zero]
  induction List.range (n + 1) with
  | nil => rfl
  | cons i tail ih => exact ih

/-- The actual RegionToPath output recovers any intersected mask under the
Alternate rule, including the empty and rectangle paths. -/
theorem inset_region_alternate_recovers_pixels (own whole : Mask) :
    ∃ paths, insetRegion own whole = some paths ∧
      ∀ (x row : Int) (n : Nat), (x - 1, row) ∉ intersection own whole →
        alternateCoverage paths x row n =
          if own.has (x + n, row) && whole.has (x + n, row) then 1 else 0 := by
  cases cells : intersection own whole with
  | nil =>
    refine ⟨[List.replicate 4 (0, 0)], by simp [insetRegion, cells, toPath], ?_⟩
    intro x row n _
    have absent : (x + n, row) ∉ intersection own whole := by simp [cells]
    rw [empty_contour_coverage]
    simp [intersection_has_iff] at absent
    simpa [Bool.and_eq_true] using absent
  | cons first rest =>
    let bounds := scanBounds first rest
    by_cases full : rectangleArea bounds = ((first :: rest).length : Int)
    · refine ⟨[rectangleCorners bounds], ?_, ?_⟩
      · simp only [insetRegion, cells, toPath, beq_iff_eq]
        rw [ite_eq_left (show rectangleArea (scanBounds first rest) = _ from full)]
        rfl
      · intro x row n outside
        have inside (p : Cell) : p ∈ intersection own whole ↔ inRectangle bounds p :=
          full_scan_rectangle own whole first rest cells full p
        have firstBounds : inRectangle bounds first := (inside first).mp (by simp [cells])
        have loX := Int.le_trans firstBounds.1 firstBounds.2.1
        have loY := Int.le_trans firstBounds.2.2.1 firstBounds.2.2.2
        have absent : ¬inRectangle bounds (x - 1, row) := by
          intro h
          exact outside (cells ▸ (inside _).mpr h)
        rw [rectangle_alternate_recovers bounds loX loY x row n absent]
        have matchesPixel := (inside (x + n, row)).symm.trans (intersection_has_iff own whole _)
        by_cases hit : inRectangle bounds (x + n, row)
        · obtain ⟨a, b⟩ := matchesPixel.mp hit
          simp [hit, a, b]
        · have misses : ¬(own.has (x + n, row) = true ∧ whole.has (x + n, row) = true) :=
            fun has => hit (matchesPixel.mpr has)
          simp [hit, Bool.and_eq_true, misses]
    · obtain ⟨raw, traced, recovers⟩ :=
        finished_cols_recover_inset contourBounds (fun bounds own => oddDepth own bounds) own whole
      have traced' : loops (boundary (first :: rest)).length (boundary (first :: rest)) = some raw := by
        simpa only [cells] using traced
      refine ⟨finishContours raw, ?_, ?_⟩
      · simp only [insetRegion, cells, toPath, beq_iff_eq, traced']
        rw [ite_eq_right (show rectangleArea (scanBounds first rest) ≠ _ from full)]
        rfl
      · intro x row n outside
        exact recovers x row n (cells.symm ▸ outside)
private theorem reflected_crossing_winding (events : List (Int × Int)) (x : Int) :
    crossingWinding (events.map flipCrossing) x = -crossingWinding events x := by
  have reflected (w : Int) :
      (events.map flipCrossing).count (x, w) = events.count (x, -w) := by
    induction events with
    | nil => rfl
    | cons head rest ih =>
      rcases head with ⟨col, wind⟩
      have opposite : -wind = w ↔ wind = -w := by omega
      simp [List.count_cons, flipCrossing, ih, opposite]
  unfold crossingWinding
  rw [reflected 1, reflected (-1)]
  simp only [Int.neg_neg]
  omega

private theorem crossing_winding_append (a b : List (Int × Int)) (x : Int) :
    crossingWinding (a ++ b) x = crossingWinding a x + crossingWinding b x := by
  simp only [crossingWinding, List.count_append, Int.natCast_add]
  omega

private theorem winding_of_crossing_perm (a b : List (Int × Int)) (x : Int) (same : a.Perm b) :
    crossingWinding a x = crossingWinding b x := by
  simp only [crossingWinding, same.count_eq]

private def orientedContours (paths : List (List Cell)) (bounds : List (Cell × Cell)) : List (List Cell) :=
  (paths.zip (paths.map contourBounds)).map fun (p, own) => outline p (oddDepth own bounds)

def reversedOuters (paths : List (List Cell)) (bounds : List (Cell × Cell)) : List (List Cell) :=
  paths.filter fun p => decide (signedArea p ≤ 0) && oddDepth (contourBounds p) bounds

private theorem orientation_winding_change (paths : List (List Cell)) (bounds : List (Cell × Cell)) (x row : Int) :
    crossingWinding ((orientedContours paths bounds).flatMap (contourCrossings row)) x =
      crossingWinding (paths.flatMap (contourCrossings row)) x -
        2 * crossingWinding ((reversedOuters paths bounds).flatMap (contourCrossings row)) x := by
  induction paths with
  | nil => simp [orientedContours, reversedOuters, crossingWinding]
  | cons head paths ih =>
    have first := winding_of_crossing_perm _ _ x
      (outline_crossings head (oddDepth (contourBounds head) bounds) row)
    let reverse := oddDepth (contourBounds head) bounds
    change crossingWinding (contourCrossings row (outline head reverse)) x =
      crossingWinding (if signedArea head ≤ 0 ∧ reverse = true
        then (contourCrossings row head).map flipCrossing else contourCrossings row head) x at first
    have flag : (decide (signedArea head ≤ 0) && reverse) = true ↔
        signedArea head ≤ 0 ∧ reverse = true := by simp
    by_cases flips : signedArea head ≤ 0 ∧ reverse = true
    · have enabled : (decide (signedArea head ≤ 0) && oddDepth (contourBounds head) bounds) = true :=
        flag.mpr flips
      rw [ite_eq_left flips, reflected_crossing_winding] at first
      simp only [orientedContours, List.map_cons, List.zip_cons_cons, List.flatMap_cons,
        reversedOuters, List.filter_cons, enabled, ite_eq_left trivial, crossing_winding_append] at ih ⊢
      dsimp [reverse] at first
      omega
    · have disabled : ¬(decide (signedArea head ≤ 0) && oddDepth (contourBounds head) bounds) = true :=
        fun selected => flips (flag.mp selected)
      rw [ite_eq_right flips] at first
      simp only [orientedContours, List.map_cons, List.zip_cons_cons, List.flatMap_cons,
        reversedOuters, List.filter_cons, ite_eq_right disabled, crossing_winding_append] at ih ⊢
      dsimp [reverse] at first
      omega


private theorem split_paths_preserve_signed_crossings (paths : List (List Cell)) (row : Int) :
    ((paths.flatMap fun path => splitTouchingHoles path.length path).flatMap (contourCrossings row)).Perm
      (paths.flatMap (contourCrossings row)) := by
  induction paths with
  | nil => exact .nil
  | cons head tail ih =>
    simp only [List.flatMap_cons, List.flatMap_append]
    exact (splitting_touching_loops_preserves_crossings head.length head row).symm.append ih

/-- Only explicitly reversed outer contours alter the signed count at a column. -/
theorem finish_contours_winding_change (raw : List (List Cell)) (x row : Int) :
    let split := raw.flatMap fun path => splitTouchingHoles path.length path
    let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
    let bounds := ordered.map contourBounds
    crossingWinding ((finishContours raw).flatMap (contourCrossings row)) x =
      crossingWinding (raw.flatMap (contourCrossings row)) x -
        2 * crossingWinding ((reversedOuters ordered bounds).flatMap (contourCrossings row)) x := by
  dsimp only
  let split := raw.flatMap fun path => splitTouchingHoles path.length path
  let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
  let bounds := ordered.map contourBounds
  have sort : ordered.Perm split := by simpa [ordered] using row_order_perm split []
  have rawWinding := winding_of_crossing_perm _ _ x
    ((sort.flatMap_right (contourCrossings row)).trans (split_paths_preserve_signed_crossings raw row))
  change crossingWinding ((orientedContours ordered bounds).flatMap (contourCrossings row)) x = _
  rw [orientation_winding_change, rawWinding]

private def verticalSide (row : Int) (point : Cell) : Int :=
  if point.2 ≤ row then 1 else 0

private theorem edge_crossing_total (row : Int) (a b : Cell) :
    ((edgeCrossing row a b).map Prod.snd).sum = verticalSide row a - verticalSide row b := by
  rcases a with ⟨ax, ay⟩
  rcases b with ⟨bx, by_⟩
  rcases Int.lt_trichotomy ay by_ with below | same | above
  · have crossing := Raster.pixel_grid_crossing_exact ax ay (bx - ax) (by_ - ay) row false
      (by omega)
    have xEq : ax + (bx - ax) = bx := by omega
    have yEq : ay + (by_ - ay) = by_ := by omega
    simp only [Bool.false_eq_true, ↓reduceIte, xEq, yEq] at crossing
    by_cases p : ay ≤ row <;> by_cases q : by_ ≤ row
    all_goals
      simp [edgeCrossing, crossing, verticalSide, p, q] <;> first | omega | (split <;> simp_all <;> omega)
  · subst by_
    simp [edgeCrossing, Raster.pixel_grid_crossing_horizontal, verticalSide]
  · have crossing := Raster.pixel_grid_crossing_exact bx by_ (ax - bx) (ay - by_) row true
      (by omega)
    have xEq : bx + (ax - bx) = ax := by omega
    have yEq : by_ + (ay - by_) = ay := by omega
    simp only [↓reduceIte, xEq, yEq] at crossing
    by_cases p : ay ≤ row <;> by_cases q : by_ ≤ row
    all_goals
      simp [edgeCrossing, crossing, verticalSide, p, q] <;> first | omega | (split <;> simp_all <;> omega)

private theorem path_crossings_total (row : Int) (finish start : Cell) (tail : List Cell) :
    ((crossingsFrom row finish start tail).map Prod.snd).sum =
      verticalSide row start - verticalSide row finish := by
  induction tail generalizing start with
  | nil => exact edge_crossing_total row start finish
  | cons next tail ih =>
    simp only [crossingsFrom, List.map_append, List.sum_append, edge_crossing_total, ih]
    omega

private theorem contour_crossings_total (row : Int) (path : List Cell) :
    ((contourCrossings row path).map Prod.snd).sum = 0 := by
  cases path with
  | nil => rfl
  | cons first rest =>
    simp [contourCrossings, path_crossings_total]

private theorem unit_sign_length_parity (events : List (Int × Int))
    (signs : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1) :
    (events.length : Int) % 2 = (events.map Prod.snd).sum % 2 := by
  induction events with
  | nil => rfl
  | cons first rest ih =>
    have tail := ih fun e mem => signs e (List.mem_cons_of_mem _ mem)
    rcases signs first (by simp) with pos | neg <;>
      simp only [List.length_cons, Int.natCast_add, Int.natCast_one, List.map_cons,
        List.sum_cons] <;> omega

private theorem contour_crossings_even (row : Int) (path : List Cell) :
    (contourCrossings row path).length % 2 = 0 := by
  have even := unit_sign_length_parity (contourCrossings row path) (contour_crossing_signs row path)
  rw [contour_crossings_total row path] at even
  omega

/-- Closed contours have paired crossings on every aliased row. -/
theorem all_contour_crossings_even (row : Int) (paths : List (List Cell)) :
    (paths.flatMap (contourCrossings row)).length % 2 = 0 := by
  induction paths with
  | nil => rfl
  | cons head tail ih =>
    have even := contour_crossings_even row head
    simp only [List.flatMap_cons, List.length_append]
    omega


/-- Signed winding through the target column, starting with zero winding. -/
def windingNumber (paths : List (List Cell)) (x row : Int) (n : Nat) : Int :=
  (List.range (n + 1)).foldl (fun acc (i : Nat) =>
    acc + crossingWinding (paths.flatMap (contourCrossings row)) (x + i)) 0

private theorem prefix_subtract_reflections (indices : List Nat) (raw reflected : Nat → Int)
    (acc rawAcc refAcc : Int) (same : acc = rawAcc - 2 * refAcc) :
    indices.foldl (fun a i => a + (raw i - 2 * reflected i)) acc =
      indices.foldl (fun a i => a + raw i) rawAcc -
        2 * indices.foldl (fun a i => a + reflected i) refAcc := by
  induction indices generalizing acc rawAcc refAcc with
  | nil => exact same
  | cons i rest ih =>
    simp only [List.foldl_cons]
    apply ih
    omega

/-- Accumulated Winding differs by twice the contribution of precisely those
outer contours reversed by the bounding-box rule. -/
theorem finished_winding_number (raw : List (List Cell)) (x row : Int) (n : Nat) :
    let split := raw.flatMap fun path => splitTouchingHoles path.length path
    let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
    windingNumber (finishContours raw) x row n =
      windingNumber raw x row n - 2 * windingNumber (reversedOuters ordered (ordered.map contourBounds)) x row n := by
  dsimp only
  unfold windingNumber
  simp only [finish_contours_winding_change]
  exact prefix_subtract_reflections _ _ _ 0 0 0 (by decide)

/-- On the traced RegionToPath branch, an exterior pixel gains Winding
coverage exactly when its reversed outer contours have a nonzero prefix. -/
theorem traced_inset_winding_number (own whole : Mask) (first : Cell) (rest : List Cell)
    (cells : intersection own whole = first :: rest)
    (notRectangle : rectangleArea (scanBounds first rest) ≠ ((first :: rest).length : Int)) :
    ∃ raw, loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some raw ∧
      insetRegion own whole = some (finishContours raw) ∧
      ∀ (x row : Int) (n : Nat), (x - 1, row) ∉ intersection own whole →
        let split := raw.flatMap fun path => splitTouchingHoles path.length path
        let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
        windingNumber (finishContours raw) x row n =
          (if own.has (x + n, row) && whole.has (x + n, row) then 1 else 0) -
            2 * windingNumber (reversedOuters ordered (ordered.map contourBounds)) x row n := by
  obtain ⟨raw, traced, recovers⟩ := intersection_contours_recover_pixels own whole
  refine ⟨raw, traced, ?_, ?_⟩
  · have traced' : loops (boundary (first :: rest)).length (boundary (first :: rest)) = some raw := by
      simpa only [cells] using traced
    simp only [insetRegion, cells, toPath, beq_iff_eq, traced']
    rw [ite_eq_right notRectangle]
    rfl
  · intro x row n outside
    have original : windingNumber raw x row n = _ := recovers x row n outside
    dsimp only
    rw [finished_winding_number, original]

private theorem winding_parity_matches_alternate (paths : List (List Cell)) (x row : Int) (n : Nat) :
    alternateCoverage paths x row n = windingNumber paths x row n % 2 := by
  let events := paths.flatMap (contourCrossings row)
  have signed : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1 := by
    intro e mem
    obtain ⟨path, _, through⟩ := List.mem_flatMap.mp mem
    exact contour_crossing_signs row path e through
  have cols : contourColumnList row paths = events.map Prod.fst := by
    unfold events contourColumnList
    rw [List.map_flatMap]
    rfl
  unfold alternateCoverage windingNumber
  rw [cols]
  exact foldl_crossing_parity _ _ _
    (fun i => column_count_parity (x + i) events signed) 0 0 rfl

/-- RegionToPath never drops an intersected pixel under Winding, even when
outer-contour reversals add coverage outside the input mask. -/
theorem inset_winding_keeps_covered_pixels (own whole : Mask) :
    ∃ paths, insetRegion own whole = some paths ∧
      ∀ (x row : Int) (n : Nat), (x - 1, row) ∉ intersection own whole →
        own.has (x + n, row) = true → whole.has (x + n, row) = true →
          windingNumber paths x row n ≠ 0 := by
  obtain ⟨paths, found, recovers⟩ := inset_region_alternate_recovers_pixels own whole
  refine ⟨paths, found, ?_⟩
  intro x row n outside left right zero
  have parity := winding_parity_matches_alternate paths x row n
  rw [recovers x row n outside, left, right, zero] at parity
  contradiction

/-- Edges constructed by the rasterizer, evaluated at one aliased row. -/
def activeGridEdges (paths : List (List Cell)) (row : Int) : List Raster.Edge :=
  (paths.flatMap (Raster.contourEdges Raster.gridPoint)).filterMap (Raster.edgeAtRow row)

private theorem grid_segment_matches_crossing (a b : Cell) (row : Int) :
    (((Raster.Edge.new (Raster.gridPoint a) (Raster.gridPoint b)).toList.filterMap
      (Raster.edgeAtRow row)).map (fun e => (e.x, e.wind))) = edgeCrossing row a b := by
  have linked := congrArg Option.toList (Raster.grid_edge_row_crossing row a b)
  unfold edgeCrossing
  cases made : Raster.Edge.new (Raster.gridPoint a) (Raster.gridPoint b) with
  | none => simpa [made, Option.bind] using linked
  | some edge =>
    cases atRow : Raster.edgeAtRow row edge <;> simpa [made, atRow, Option.bind] using linked

private theorem chain_matches_crossings (row : Int) (finish start : Cell) (tail : List Cell) :
    (((Raster.edgeChain Raster.gridPoint finish start tail).filterMap (Raster.edgeAtRow row)).map
      (fun e => (e.x, e.wind))) = crossingsFrom row finish start tail := by
  induction tail generalizing start with
  | nil => exact grid_segment_matches_crossing start finish row
  | cons next tail ih =>
    simp only [Raster.edgeChain, List.filterMap_append, List.map_append, crossingsFrom,
      grid_segment_matches_crossing, ih]

private theorem contour_edges_match_crossings (row : Int) (path : List Cell) :
    (((Raster.contourEdges Raster.gridPoint path).filterMap (Raster.edgeAtRow row)).map
      (fun e => (e.x, e.wind))) = contourCrossings row path := by
  cases path with
  | nil => rfl
  | cons first rest =>
    rw [Raster.contour_edges_form_chain]
    exact chain_matches_crossings row first first rest

/-- The row's positioned edge list emits exactly the contour's signed crossings. -/
theorem active_grid_edges_crossings (paths : List (List Cell)) (row : Int) :
    (activeGridEdges paths row).map (fun e => (e.x, e.wind)) = paths.flatMap (contourCrossings row) := by
  induction paths with
  | nil => rfl
  | cons path rest ih =>
    simp only [activeGridEdges, List.flatMap_cons, List.filterMap_append, List.map_append,
      contour_edges_match_crossings] at ih ⊢
    rw [ih]

private theorem count_through_column (columns : List Int) (col : Int) :
    columns.countP (fun x => decide (x ≤ col)) =
      columns.countP (fun x => decide (x ≤ col - 1)) + columns.count col := by
  induction columns with
  | nil => rfl
  | cons x rest ih =>
    by_cases same : x = col
    · subst x
      have before : ¬col ≤ col - 1 := by omega
      simp [before, ih, Nat.add_assoc]
    · by_cases before : x ≤ col - 1
      · have within : x ≤ col := by omega
        simp [before, within, same, ih, Nat.add_comm, Nat.add_left_comm]
      · have within : ¬x ≤ col := by omega
        simp [before, within, same, ih]

private theorem accumulated_crossing_count (columns : List Int) (x : Int)
    (leftmost : ∀ col ∈ columns, x ≤ col) (k : Nat) :
    (List.range k).foldl (fun acc (i : Nat) => acc + (columns.count (x + i) : Int)) 0 =
      (columns.countP (fun c => decide (c ≤ x + k - 1)) : Int) := by
  induction k with
  | zero =>
    have zero : columns.countP (fun c => decide (c ≤ x - 1)) = 0 := by
      induction columns with
      | nil => rfl
      | cons c rest ih =>
        have lower := leftmost c (by simp)
        have below : ¬c ≤ x - 1 := by omega
        simp [below, ih (fun a mem => leftmost a (List.mem_cons_of_mem _ mem))]
    simpa using congrArg Int.ofNat zero.symm
  | succ n ih =>
    have next : x + (↑(n + 1) : Int) - 1 = x + n := by omega
    rw [List.range_succ, List.foldl_append, List.foldl_cons, List.foldl_nil, ih, next]
    have counted := congrArg Int.ofNat (count_through_column columns (x + n))
    exact counted.symm

private theorem minimum_lower_bounds (columns : List Int) (seed : Int) :
    (columns.foldl min seed) ≤ seed ∧ ∀ col ∈ columns, (columns.foldl min seed) ≤ col := by
  induction columns generalizing seed with
  | nil => simp
  | cons c rest ih =>
    simp only [List.foldl_cons]
    obtain ⟨edge, others⟩ := ih (min seed c)
    refine ⟨Int.le_trans edge (Int.min_le_left _ _), ?_⟩
    intro x member
    rcases List.mem_cons.mp member with here | later
    · subst x
      exact Int.le_trans edge (Int.min_le_right _ _)
    · exact others x later

/-- Feeding the positioned contour edges to the actual Alternate span builder
gives the input mask on every row, with no restriction on the target column. -/
theorem inset_region_alternate_spans (own whole : Mask) :
    ∃ paths, insetRegion own whole = some paths ∧
      ∀ col row : Int,
        Raster.covers (Raster.spans false (Raster.sortBy (·.x) (activeGridEdges paths row))) col ↔
          own.has (col, row) = true ∧ whole.has (col, row) = true := by
  obtain ⟨paths, output, coverage⟩ := inset_region_alternate_recovers_pixels own whole
  refine ⟨paths, output, ?_⟩
  intro col row
  let events := contourColumnList row paths
  let edges := activeGridEdges paths row
  have columnList : edges.map (·.x) = events := by
    have result := congrArg (List.map Prod.fst) (active_grid_edges_crossings paths row)
    simp only [List.map_map, List.map_flatMap, Function.comp_def] at result
    exact result
  have even : edges.length % 2 = 0 := by
    have sameLength := congrArg List.length (active_grid_edges_crossings paths row)
    rw [List.length_map] at sameLength
    exact sameLength ▸ all_contour_crossings_even row paths
  have spanParity := Raster.alternate_sorted_span_parity edges col even
  have counts : edges.countP (fun e => decide (e.x ≤ col)) = events.countP (fun c => decide (c ≤ col)) := by
    rw [← columnList, List.countP_map]
    rfl
  let x := events.foldl min (min col own.origin.1)
  obtain ⟨belowSeed, leftmost⟩ := minimum_lower_bounds events (min col own.origin.1)
  have beforeCol : x ≤ col := Int.le_trans belowSeed (Int.min_le_left _ _)
  have beforeMask : x ≤ own.origin.1 := Int.le_trans belowSeed (Int.min_le_right _ _)
  let n := (col - x).toNat
  have target : x + (n : Int) = col := by
    dsimp only [n]
    omega
  have exterior : (x - 1, row) ∉ intersection own whole := by
    intro member
    have present := (intersection_has_iff own whole _).mp member
    have before : ¬own.origin.1 ≤ x - 1 := by omega
    simp [Mask.has, before] at present
  have parity := coverage x row n exterior
  unfold alternateCoverage at parity
  change ((List.range (n + 1)).foldl (fun acc (i : Nat) =>
    acc + (events.count (x + i) : Int)) 0) % 2 = _ at parity
  rw [accumulated_crossing_count events x leftmost, show x + (↑(n + 1) : Int) - 1 = col by omega, target] at parity
  rw [counts] at spanParity
  apply spanParity.trans
  by_cases inside : own.has (col, row) = true ∧ whole.has (col, row) = true
  · have odd : (events.countP (fun c => decide (c ≤ col)) : Int) % 2 = 1 := by
      simpa [inside.1, inside.2] using parity
    exact ⟨fun _ => inside, fun _ => by omega⟩
  · have evenCount : (events.countP (fun c => decide (c ≤ col)) : Int) % 2 = 0 := by
      simpa [Bool.and_eq_true, inside] using parity
    exact ⟨fun odd => by omega, fun present => False.elim (inside present)⟩

/-- Rasterizing the actual Inset RegionToPath result on the aliased pixel grid
sets exactly the intersected pixels inside any destination viewport. -/
theorem inset_region_alternate_rasterize_pixels (own whole : Mask) :
    ∃ paths, insetRegion own whole = some paths ∧
      ∀ (w h row col : Nat), col < w → row < h →
        (((Raster.rasterize (paths.map (·.map Raster.gridPoint)) false none w h)[row * w + col]?).getD 0 ≠ 0 ↔
          own.has (col, row) = true ∧ whole.has (col, row) = true) := by
  obtain ⟨paths, found, spans⟩ := inset_region_alternate_spans own whole
  refine ⟨paths, found, ?_⟩
  intro w h row col xInside yInside
  exact (Raster.alternate_rasterize_pixel_iff paths w h row col xInside yInside).trans (spans col row)
private theorem grid_crossing_sign_total (paths : List (List Cell)) (row : Int) :
    (((activeGridEdges paths row).map (·.wind))).sum = 0 := by
  have winds := congrArg (List.map Prod.snd) (active_grid_edges_crossings paths row)
  simp only [List.map_map, Function.comp_def] at winds
  rw [winds]
  clear winds
  induction paths with
  | nil => rfl
  | cons path tail ih =>
    simp only [List.flatMap_cons, List.map_append, List.sum_append, contour_crossings_total, ih, Int.zero_add]

/-- Sum the signed crossings at and to the left of a pixel column. -/
def signedThrough (events : List (Int × Int)) (x : Int) : Int :=
  ((events.filter fun e => decide (e.1 ≤ x)).map Prod.snd).sum

private theorem signed_at_column (events : List (Int × Int)) (x : Int)
    (signs : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1) :
    (((events.filter fun e => e.1 == x).map Prod.snd)).sum = crossingWinding events x := by
  induction events with
  | nil => rfl
  | cons head rest ih =>
    rcases head with ⟨col, wind⟩
    have later := ih (fun e mem => signs e (List.mem_cons_of_mem _ mem))
    have unit := signs (col, wind) (by simp)
    rcases unit with sign | sign <;> change wind = _ at sign <;> subst wind
    all_goals
      by_cases same : col = x
      · subst col
        simp [later, crossingWinding, Int.natCast_add] <;> omega
      · simp [later, crossingWinding, same]

private theorem signed_through_next (events : List (Int × Int)) (x : Int) :
    signedThrough events x = signedThrough events (x - 1) +
      ((events.filter fun e => e.1 == x).map Prod.snd).sum := by
  induction events with
  | nil => rfl
  | cons e rest ih =>
    rcases e with ⟨col, wind⟩
    by_cases same : col = x
    · subst col
      have before : ¬x ≤ x - 1 := by omega
      unfold signedThrough at ih ⊢
      simp [before, ih, Int.add_left_comm]
    · by_cases before : col ≤ x - 1
      · have inside : col ≤ x := by omega
        unfold signedThrough at ih ⊢
        simp [inside, before, same, ih, Int.add_assoc]
      · have outside : ¬col ≤ x := by omega
        simpa [signedThrough, before, same, outside] using ih

private theorem signed_prefix_from_left (events : List (Int × Int)) (start : Int)
    (before : ∀ e ∈ events, start ≤ e.1)
    (signs : ∀ e ∈ events, e.2 = 1 ∨ e.2 = -1) (n : Nat) :
    ((List.range n).foldl (fun acc (i : Nat) => acc + crossingWinding events (start + i)) 0) =
      signedThrough events (start + n - 1) := by
  induction n with
  | zero =>
    have clear : (events.filter fun e => decide (e.1 ≤ start - 1)) = [] := by
      apply List.filter_eq_nil_iff.mpr
      intro e member
      have left := before e member
      have after : ¬e.1 ≤ start - 1 := by omega
      simp [after]
    simp [signedThrough, clear]
  | succ k ih =>
    have last : start + (↑(k + 1) : Int) - 1 = start + k := by omega
    rw [List.range_succ, List.foldl_append, List.foldl_cons, List.foldl_nil, ih, last]
    rw [signed_through_next events (start + k), signed_at_column events (start + k) signs]

private theorem winding_number_equals_signed_prefix (paths : List (List Cell)) (start row : Int)
    (n : Nat) (before : ∀ e ∈ paths.flatMap (contourCrossings row), start ≤ e.1) :
    windingNumber paths start row n =
      signedThrough (paths.flatMap (contourCrossings row)) (start + n) := by
  let events := paths.flatMap (contourCrossings row)
  have signs (e : Int × Int) (member : e ∈ events) : e.2 = 1 ∨ e.2 = -1 := by
    obtain ⟨path, _, through⟩ := List.mem_flatMap.mp member
    exact contour_crossing_signs row path e through
  unfold windingNumber
  have counted := signed_prefix_from_left events start before signs (n + 1)
  have last : start + (↑(n + 1) : Int) - 1 = start + n := by omega
  rw [last] at counted
  change _ = _ at counted
  exact counted

private theorem signed_through_grid_edges (paths : List (List Cell)) (row x : Int) :
    signedThrough (paths.flatMap (contourCrossings row)) x =
      (((activeGridEdges paths row).filter fun e => decide (e.x ≤ x)).map (·.wind)).sum := by
  unfold signedThrough
  rw [← active_grid_edges_crossings paths row, List.filter_map, List.map_map]
  rfl

private theorem winding_number_equals_positioned_prefix (paths : List (List Cell)) (start row : Int)
    (n : Nat) (before : ∀ e ∈ paths.flatMap (contourCrossings row), start ≤ e.1) :
    windingNumber paths start row n =
      (((activeGridEdges paths row).filter fun e => decide (e.x ≤ start + n)).map (·.wind)).sum := by
  rw [winding_number_equals_signed_prefix paths start row n before, signed_through_grid_edges]

private theorem winding_grid_pixel_prefix (paths : List (List Cell)) (w h row col : Nat)
    (inWidth : col < w) (inHeight : row < h) :
    ((Raster.rasterize (paths.map (·.map Raster.gridPoint)) true none w h)[row * w + col]?).getD 0 ≠ 0 ↔
      (((activeGridEdges paths row).filter fun e => decide (e.x ≤ (col : Int))).map (·.wind)).sum ≠ 0 := by
  have balance (y : Int) :
      ((((paths.flatMap (Raster.contourEdges Raster.gridPoint)).filterMap (Raster.edgeAtRow y))).map (·.wind)).sum = 0 :=
    grid_crossing_sign_total paths y
  exact (Raster.winding_rasterize_pixel_iff paths w h row col balance inWidth inHeight).trans
    (Raster.winding_sorted_span_prefix _ (col : Int) (grid_crossing_sign_total paths row))

/-- The actual aliased Winding buffer keeps every intersection pixel. Other
pixels are covered exactly when their signed crossing prefix is nonzero. -/
theorem inset_region_winding_rasterize_pixels (own whole : Mask) :
    ∃ paths, insetRegion own whole = some paths ∧
      ∀ (w h row col : Nat), col < w → row < h →
        let buffer := Raster.rasterize (paths.map (·.map Raster.gridPoint)) true none w h
        let covered := (buffer[row * w + col]?).getD 0 ≠ 0
        (covered ↔ signedThrough (paths.flatMap (contourCrossings row)) col ≠ 0) ∧
          (own.has (col, row) = true → whole.has (col, row) = true → covered) := by
  obtain ⟨paths, found, keeps⟩ := inset_winding_keeps_covered_pixels own whole
  refine ⟨paths, found, ?_⟩
  intro w h row col inWidth inHeight
  dsimp only
  have coverage := winding_grid_pixel_prefix paths w h row col inWidth inHeight
  refine ⟨by simpa only [signed_through_grid_edges] using coverage, ?_⟩
  intro ownHas wholeHas
  apply coverage.mpr
  let cols := contourColumnList row paths
  let start := cols.foldl min (min (col : Int) own.origin.1)
  obtain ⟨seed, all⟩ := minimum_lower_bounds cols (min (col : Int) own.origin.1)
  have beforeCol : start ≤ (col : Int) := Int.le_trans seed (Int.min_le_left _ _)
  have beforeMask : start ≤ own.origin.1 := Int.le_trans seed (Int.min_le_right _ _)
  let n := ((col : Int) - start).toNat
  have ends : start + (n : Int) = (col : Int) := by dsimp [n]; omega
  have exterior : (start - 1, (row : Int)) ∉ intersection own whole := by
    intro member
    have present := (intersection_has_iff own whole _).mp member
    have before : ¬own.origin.1 ≤ start - 1 := by omega
    simp [Mask.has, before] at present
  have atLeft (e : Int × Int) (mem : e ∈ paths.flatMap (contourCrossings row)) : start ≤ e.1 := by
    apply all
    have colMem : e.1 ∈ (paths.flatMap (contourCrossings row)).map Prod.fst :=
      List.mem_map.mpr ⟨e, mem, rfl⟩
    rw [List.map_flatMap] at colMem
    exact colMem
  have numbered := winding_number_equals_positioned_prefix paths start row n atLeft
  rw [ends] at numbered
  rw [← numbered]
  exact keeps start row n exterior (by simpa only [ends] using ownHas) (by simpa only [ends] using wholeHas)

/-- On the traced branch, the Winding byte is nonzero exactly when the original
pixel indicator minus twice the reversed outer contours' contribution is nonzero. -/
theorem traced_inset_winding_rasterize_correction (own whole : Mask) (first : Cell) (rest : List Cell)
    (cells : intersection own whole = first :: rest)
    (notRectangle : rectangleArea (scanBounds first rest) ≠ ((first :: rest).length : Int)) :
    ∃ raw, loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some raw ∧
      insetRegion own whole = some (finishContours raw) ∧
      ∀ (w h row col : Nat), col < w → row < h →
        let split := raw.flatMap fun path => splitTouchingHoles path.length path
        let ordered := split.foldl (fun acc p => insertByTopLeft p acc) []
        let reversed := reversedOuters ordered (ordered.map contourBounds)
        let buffer := Raster.rasterize ((finishContours raw).map (·.map Raster.gridPoint)) true none w h
        ((buffer[row * w + col]?).getD 0 ≠ 0 ↔
          (if own.has (col, row) && whole.has (col, row) then 1 else 0) -
            2 * signedThrough (reversed.flatMap (contourCrossings row)) col ≠ 0) := by
  obtain ⟨raw, traced, result, correction⟩ := traced_inset_winding_number own whole first rest cells notRectangle
  refine ⟨raw, traced, result, ?_⟩
  intro w h row col inWidth inHeight
  dsimp only
  let ordered := (raw.flatMap fun path => splitTouchingHoles path.length path).foldl
    (fun acc p => insertByTopLeft p acc) []
  let reversed := reversedOuters ordered (ordered.map contourBounds)
  let final := finishContours raw
  let columns := contourColumnList row final ++ contourColumnList row reversed
  let start := columns.foldl min (min (col : Int) own.origin.1)
  obtain ⟨seed, all⟩ := minimum_lower_bounds columns (min (col : Int) own.origin.1)
  have beforeCol : start ≤ (col : Int) := Int.le_trans seed (Int.min_le_left _ _)
  have beforeMask : start ≤ own.origin.1 := Int.le_trans seed (Int.min_le_right _ _)
  have atLeft (paths : List (List Cell)) (included : ∀ x ∈ contourColumnList row paths, x ∈ columns)
      (e : Int × Int) (mem : e ∈ paths.flatMap (contourCrossings row)) : start ≤ e.1 := by
    apply all _ (included _ ?_)
    have colMem : e.1 ∈ (paths.flatMap (contourCrossings row)).map Prod.fst :=
      List.mem_map.mpr ⟨e, mem, rfl⟩
    rw [List.map_flatMap] at colMem
    exact colMem
  let n := ((col : Int) - start).toNat
  have target : start + (n : Int) = col := by dsimp [n]; omega
  have exterior : (start - 1, (row : Int)) ∉ intersection own whole := by
    intro member
    have present := (intersection_has_iff own whole _).mp member
    have before : ¬own.origin.1 ≤ start - 1 := by omega
    simp [Mask.has, before] at present
  have result := winding_grid_pixel_prefix final w h row col inWidth inHeight
  have finalPrefix := winding_number_equals_positioned_prefix final start row n
    (atLeft final fun x mem => List.mem_append_left _ mem)
  have reversePrefix := winding_number_equals_signed_prefix reversed start row n
    (atLeft reversed fun x mem => List.mem_append_right _ mem)
  have difference := correction start row n exterior
  change windingNumber final start row n = _ - 2 * windingNumber reversed start row n at difference
  rw [target] at finalPrefix reversePrefix difference
  rw [← finalPrefix, difference, reversePrefix] at result
  exact result

set_option maxHeartbeats 1200000 in
/-- A component in the bounds of another component can acquire a Winding
pixel in its hole while the Alternate buffer still leaves the hole clear. -/
theorem overlapping_bounds_winding_center :
    let own : Mask := ⟨(0, 0), 7, 7, 558594095792383⟩
    let whole : Mask := ⟨(0, 0), 7, 7, 562949953421311⟩
    (insetRegion own whole).map (fun paths =>
      let figs := paths.map (·.map Raster.gridPoint)
      ((Raster.rasterize figs false none 7 7)[24]?.getD 0,
        (Raster.rasterize figs true none 7 7)[24]?.getD 0)) = some (0, 1) := by
  decide +kernel
end Kikizake.GdiPlus.InsetRoute
