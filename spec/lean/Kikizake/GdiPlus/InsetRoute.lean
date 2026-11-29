import Kikizake.GdiPlus.Inset
import Kikizake.GdiPlus.Raster
import Kikizake.GdiPlus.WideRoute

/-! Inset widening clips the solid or dashed outline of each closed figure to the whole
path mask. Open figures use ordinary centered widening. -/
namespace Kikizake.GdiPlus.InsetRoute

open Kikizake.GdiPlus.Flatten
open Kikizake.GdiPlus.Inset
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

private def insetWith (fuel : Nat) (d : Bool) (pen : Pen) (dash : Option DashStyle) (m : List Nat)
    (flatness : Nat) (winding : Bool) (path : List Pt) : Option (List Int) := do
  let r := ops d
  match inverse r m with
  | none => pure [-1]
  | some minv =>
    let outline p world :=
      match dash with
      | none => pure (centeredFromWorld d p m minv world)
      | some ds => dashedFromWorld fuel d p ds m minv world
    let world ← flattenedWorld d m minv flatness path
    if !hasClosedFigure world then
      pure (0 :: encodePoints (← outline pen world))
    else
      let whole ← deviceMask r m winding path
      let double := { pen with width := r.add pen.width pen.width }
      let outlines ← (figures path).mapM fun f => do
        let world ← flattenedWorld d m minv flatness f
        if figClosed f then do
          let border ← match dash with
            | some ds =>
              if (dashPattern ds).isSome then
                insetDashFromWorld fuel d pen ds m minv world
              else outline double world
            | none => outline double world
          let own ← deviceMask r identity true border
          pure (regionPoints (← insetRegion own whole))
        else outline pen world
      pure (0 :: encodePoints outlines.flatten)

def insetOutline (d : Bool) (pen : Pen) (m : List Nat) (flatness : Nat) (winding : Bool)
    (path : List Pt) : Option (List Int) :=
  insetWith 0 d pen none m flatness winding path

def dashedInsetOutline (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (flatness : Nat) (winding : Bool) (path : List Pt) : Option (List Int) :=
  insetWith fuel d pen (some dash) m flatness winding path

theorem open_figures_keep_the_centered_route (d : Bool) (pen : Pen) (m minv : List Nat)
    (flatness : Nat) (winding : Bool) (path world : List Pt)
    (hinv : inverse (ops d) m = some minv) (hworld : flattenedWorld d m minv flatness path = some world)
    (hopen : hasClosedFigure world = false) :
    insetOutline d pen m flatness winding path = centeredOutline d pen m flatness path := by
  simp [insetOutline, insetWith, centeredOutline, centeredPath, hinv, hworld, hopen, Option.pure_def]

theorem open_dashed_figures_keep_the_centered_route (fuel : Nat) (d : Bool) (pen : Pen)
    (dash : DashStyle) (m minv : List Nat) (flatness : Nat) (winding : Bool) (path world : List Pt)
    (hinv : inverse (ops d) m = some minv) (hworld : flattenedWorld d m minv flatness path = some world)
    (hopen : hasClosedFigure world = false) :
    dashedInsetOutline fuel d pen dash m flatness winding path =
      dashedOutline fuel d pen dash m flatness path := by
  simp [dashedInsetOutline, insetWith, dashedOutline, hinv, hworld, hopen]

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

end Kikizake.GdiPlus.InsetRoute
