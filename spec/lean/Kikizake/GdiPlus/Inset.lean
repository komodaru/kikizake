import Kikizake.Mirror

/-! The pixel intersection and RegionToPath part of GDI+ pen inset. The input masks are
the aliased device pixels of a closed figure's centered double-width outline and of the
whole path. The output figures use the model's corner order and diagonalization rules. -/
namespace Kikizake.GdiPlus.Inset

abbrev Cell := Int × Int
abbrev Edge := Cell × Cell

structure Mask where
  origin : Cell
  width : Nat
  height : Nat
  bits : Nat

def Mask.has (m : Mask) (p : Cell) : Bool :=
  let x := p.1 - m.origin.1
  let y := p.2 - m.origin.2
  decide (0 ≤ x ∧ x < m.width ∧ 0 ≤ y ∧ y < m.height) &&
    m.bits.testBit (y.toNat * m.width + x.toNat)

def Mask.cells (m : Mask) : List Cell :=
  (List.range m.height).flatMap fun y =>
    (List.range m.width).filterMap fun x =>
      if m.bits.testBit (y * m.width + x) then
        some (m.origin.1 + x, m.origin.2 + y)
      else none

theorem mask_cells_iff (m : Mask) (p : Cell) : p ∈ m.cells ↔ m.has p = true := by
  rcases p with ⟨px, py⟩
  simp only [Mask.cells, List.mem_flatMap, List.mem_filterMap, List.mem_range, Mask.has,
    Bool.and_eq_true, decide_eq_true_eq]
  constructor
  · rintro ⟨y, hy, x, hx, h⟩
    split at h
    next hbit =>
      cases h
      have dx : m.origin.1 + (x : Int) - m.origin.1 = x := by omega
      have dy : m.origin.2 + (y : Int) - m.origin.2 = y := by omega
      simp only [dx, dy, Int.toNat_natCast]
      exact ⟨by omega, hbit⟩
    next => contradiction
  · rintro ⟨⟨hx0, hx, hy0, hy⟩, hbit⟩
    let x := (px - m.origin.1).toNat
    let y := (py - m.origin.2).toNat
    have eqx : m.origin.1 + (x : Int) = px := by dsimp [x]; omega
    have eqy : m.origin.2 + (y : Int) = py := by dsimp [y]; omega
    refine ⟨y, by dsimp [y]; omega, x, by dsimp [x]; omega, ?_⟩
    change m.bits.testBit (y * m.width + x) = true at hbit
    simp [hbit, eqx, eqy]

theorem mask_cells_nodup (m : Mask) : m.cells.Nodup := by
  change List.Pairwise (· ≠ ·) m.cells
  rw [Mask.cells, List.pairwise_flatMap]
  constructor
  · intro row _
    refine List.Pairwise.filterMap _ ?_ List.nodup_range
    intro x x' hx p hp p' hp'
    split at hp <;> split at hp' <;> simp_all
    intro he
    have hcol := congrArg Prod.fst (hp.trans (he.trans hp'.symm))
    exact hx (by omega)
  · refine List.Pairwise.imp ?_ List.nodup_range
    intro y y' hy p hp p' hp'
    obtain ⟨x, _, hx⟩ := List.mem_filterMap.mp hp
    obtain ⟨x', _, hx'⟩ := List.mem_filterMap.mp hp'
    split at hx <;> split at hx' <;> simp_all
    intro he
    have hrow := congrArg Prod.snd (hx.trans (he.trans hx'.symm))
    exact hy (by omega)

def intersection (own whole : Mask) : List Cell :=
  own.cells.filter whole.has

theorem intersection_contained (own whole : Mask) (point : Cell)
    (h : point ∈ intersection own whole) : point ∈ own.cells ∧ whole.has point = true := by
  simpa [intersection, List.mem_filter] using h

theorem intersection_has_iff (own whole : Mask) (p : Cell) :
    p ∈ intersection own whole ↔ own.has p = true ∧ whole.has p = true := by
  simp only [intersection, List.mem_filter, mask_cells_iff]

theorem intersection_nodup (own whole : Mask) : (intersection own whole).Nodup :=
  (mask_cells_nodup own).filter _

private def plus (a b : Cell) : Cell := (a.1 + b.1, a.2 + b.2)
private def minus (a b : Cell) : Cell := (a.1 - b.1, a.2 - b.2)
private def before (a b : Cell) : Bool :=
  a.1 < b.1 || (a.1 == b.1 && a.2 < b.2)

def boundary (cells : List Cell) : List Edge :=
  cells.flatMap fun (x, y) =>
    [((x - 1, y), ((x, y), (0, 1))),
     ((x, y + 1), ((x, y + 1), (1, 0))),
     ((x + 1, y), ((x + 1, y + 1), (0, -1))),
     ((x, y - 1), ((x + 1, y), (-1, 0)))].filterMap fun (neighbor, edge) =>
      if cells.contains neighbor then none else some edge

theorem boundary_enters_cell (cells : List Cell) (x y : Int) :
    ((x, y), (0, 1)) ∈ boundary cells ↔ (x, y) ∈ cells ∧ (x - 1, y) ∉ cells := by
  simp only [boundary, List.mem_flatMap, List.mem_filterMap, List.mem_cons, List.not_mem_nil, or_false]
  constructor
  · rintro ⟨⟨a, b⟩, hcell, e, he, hout⟩
    rcases he with h | h | h | h <;> subst e <;> split at hout
    all_goals simp_all
  · rintro ⟨hcell, hleft⟩
    exact ⟨(x, y), hcell, ((x - 1, y), (x, y), (0, 1)), Or.inl rfl, by simp [hleft]⟩

theorem boundary_leaves_cell (cells : List Cell) (x y : Int) :
    ((x, y + 1), (0, -1)) ∈ boundary cells ↔ (x - 1, y) ∈ cells ∧ (x, y) ∉ cells := by
  simp only [boundary, List.mem_flatMap, List.mem_filterMap, List.mem_cons, List.not_mem_nil, or_false]
  constructor
  · rintro ⟨⟨a, b⟩, hcell, e, he, hout⟩
    rcases he with h | h | h | h <;> subst e <;> split at hout
    all_goals simp_all
    have hb : b = y := hout.2
    subst b
    have ha : a = x - 1 := by omega
    subst a
    exact hcell
  · rintro ⟨hleft, hcell⟩
    refine ⟨(x - 1, y), hleft, ((x - 1 + 1, y), (x - 1 + 1, y + 1), (0, -1)),
      Or.inr (Or.inr (Or.inl rfl)), ?_⟩
    simp [hcell]

/-- Signed winding change at a pixel column of the directed cell boundary. -/
def verticalWinding (edges : List Edge) (x y : Int) : Int :=
  (if edges.contains ((x, y), (0, 1)) then 1 else 0) -
    (if edges.contains ((x, y + 1), (0, -1)) then 1 else 0)

private theorem crossing_recovers_next (cells : List Cell) (x y : Int) :
    (if cells.contains (x - 1, y) then 1 else 0) + verticalWinding (boundary cells) x y =
      (if cells.contains (x, y) then 1 else 0) := by
  by_cases hleft : (x - 1, y) ∈ cells <;> by_cases hright : (x, y) ∈ cells <;>
    simp [verticalWinding, boundary_enters_cell, boundary_leaves_cell, hleft, hright]

/-- Before diagonalization, accumulate the signed vertical boundary crossings from
an exterior cell. The winding number is one exactly at the intersected pixels. -/
theorem boundary_recovers_inset_cell (own whole : Mask) (x y : Int) (n : Nat)
    (outside : (x - 1, y) ∉ intersection own whole) :
    ((List.range (n + 1)).foldl (fun winding (i : Nat) =>
      winding + verticalWinding (boundary (intersection own whole)) (x + i) y) 0) =
    (if own.has (x + n, y) && whole.has (x + n, y) then 1 else 0) := by
  let cells := intersection own whole
  have recovered (count : Nat) :
      ((List.range count).foldl (fun winding (i : Nat) =>
        winding + verticalWinding (boundary cells) (x + i) y) 0) =
        (if cells.contains (x + count - 1, y) then 1 else 0) := by
    induction count with
    | zero => simp [cells, outside]
    | succ count ih =>
      have hnext : x + (↑(count + 1) : Int) - 1 = x + count := by omega
      rw [List.range_succ, List.foldl_append, List.foldl_cons, List.foldl_nil, ih, crossing_recovers_next, hnext]
  have hx : x + (↑(n + 1) : Int) - 1 = x + n := by omega
  rw [recovered (n + 1), hx]
  simp [cells, intersection_has_iff, Bool.and_eq_true]

/-- Take the first outgoing edge in row insertion order on a tie of start coordinates. -/
def startEdge (edges : List Edge) : Option Edge :=
  edges.foldl (fun best edge =>
    match best with
    | none => some edge
    | some current => if before edge.1 current.1 then some edge else best) none

def nextEdge (edges : List Edge) (pos dir : Cell) : Option Edge :=
  let left := (pos, (dir.2, -dir.1))
  if edges.contains left then some left else edges.find? (fun e => e.1 == pos)

def traceLoop (start firstDir : Cell) : Nat → Cell → Cell → List Edge →
    List Cell → Option (List Cell × List Edge)
  | 0, _, _, _, _ => none
  | fuel + 1, pos, dir, edges, corners => do
    let next := plus pos dir
    let first := (start, firstDir)
    let edges := if next == start && !edges.contains first then edges ++ [first] else edges
    let e ← nextEdge edges next dir
    let edges := edges.erase e
    let corners := if e.2 != dir then next :: corners else corners
    if next == start && e.2 == firstDir then
      some (corners.reverse, edges)
    else
      traceLoop start firstDir fuel next e.2 edges corners

def loops : Nat → List Edge → Option (List (List Cell))
  | 0, edges => if edges.isEmpty then some [] else none
  | fuel + 1, edges =>
    match startEdge edges with
    | none => some []
    | some e => do
      let (corners, remaining) ← traceLoop e.1 e.2 (edges.length + 1) e.1 e.2 (edges.erase e) []
      pure (corners :: (← loops fuel remaining))

def topLeft (points : List Cell) : Cell :=
  let beforeRow (a b : Cell) := before (a.2, a.1) (b.2, b.1)
  match points with
  | [] => (0, 0)
  | p :: rest => rest.foldl (fun best q => if beforeRow q best then q else best) p

def signedArea (points : List Cell) : Int :=
  (points.zip (points.drop 1 ++ points.take 1)).foldl
    (fun area (a, b) => area + a.1 * b.2 - b.1 * a.2) 0

def bottomCorner (a q b : Cell) : Bool :=
  let vertical (x y : Cell) := x.1 == y.1 && x.2 != y.2
  let horizontal (x y : Cell) := x.2 == y.2 && x.1 != y.1
  if vertical a q && q.2 > a.2 && horizontal q b then
    q.2 - a.2 == 1 || b.1 - q.1 == -1
  else if vertical q b && q.2 > b.2 && horizontal a q then
    q.2 - b.2 == 1 || a.1 - q.1 == -1
  else false

def sameDirection (a b : Cell) : Bool :=
  a.1 * b.2 - b.1 * a.2 == 0 && a.1 * b.1 + a.2 * b.2 > 0

def diagonalize : Nat → Nat → Array Cell → Array Cell
  | 0, _, points => points
  | fuel + 1, i, points =>
    if i ≥ points.size || points.size ≤ 2 then points else
    let a := points.getD (i - 1) (0, 0)
    let q := points.getD i (0, 0)
    let b := points.getD ((i + 1) % points.size) (0, 0)
    if !bottomCorner a q b then diagonalize fuel (i + 1) points else
    let points := points.eraseIdxIfInBounds i
    let a0 := points.getD (i - 2) (0, 0)
    let a1 := points.getD (i - 1) (0, 0)
    let b := points.getD (i % points.size) (0, 0)
    if i ≥ 3 && sameDirection (minus a1 a0) (minus b a1) then
      diagonalize fuel (i - 1) (points.eraseIdxIfInBounds (i - 1))
    else diagonalize fuel i points

private def firstTouch (corners : List Cell) : Option (Nat × Nat) :=
  corners.zipIdx.findSome? fun (p, end_) =>
    let begin := (corners.take end_).idxOf p
    if begin < end_ then some (begin, end_) else none

private theorem first_touch_returns_equal_vertices (corners : List Cell) (start stop : Nat)
    (h : firstTouch corners = some (start, stop)) :
    ∃ point, start < stop ∧ corners[start]? = some point ∧ corners[stop]? = some point := by
  unfold firstTouch at h
  obtain ⟨⟨point, j⟩, member, found⟩ := List.exists_of_findSome?_eq_some h
  dsimp only at found
  split at found
  · rename_i earlier
    simp only [Option.some.injEq, Prod.mk.injEq] at found
    obtain ⟨hjStart, hjStop⟩ := found
    subst start
    subst stop
    have jbound : j < corners.length := by
      simpa using List.snd_lt_of_mem_zipIdx member
    have earlierInTake : (corners.take j).idxOf point < (corners.take j).length := by
      rw [List.length_take]
      omega
    have first : (corners.take j)[(corners.take j).idxOf point]? = some point := by
      rw [List.getElem?_eq_getElem earlierInTake, List.getElem_idxOf earlierInTake]
    rw [List.getElem?_take_of_lt earlier] at first
    exact ⟨point, earlier, first, List.mk_mem_zipIdx_iff_getElem?.mp member⟩
  · contradiction

def splitTouchingHoles : Nat → List Cell → List (List Cell)
  | 0, corners => [corners]
  | n + 1, corners =>
    if signedArea corners ≤ 0 then [corners] else
    match firstTouch corners with
    | none => [corners]
    | some (begin, end_) =>
      splitTouchingHoles n (corners.take begin ++ corners.drop end_) ++
      splitTouchingHoles n ((corners.drop begin).take (end_ - begin))

/-- The split decision is independent of the fuel. A split always uses two
occurrences of the same point, and both parts are shorter than the input. -/
theorem split_touching_step (corners : List Cell) :
    (∀ n, splitTouchingHoles (n + 1) corners = [corners]) ∨
      ∃ begin end_ point, begin < end_ ∧ corners[begin]? = some point ∧ corners[end_]? = some point ∧
        (corners.take begin ++ corners.drop end_).length < corners.length ∧
        ((corners.drop begin).take (end_ - begin)).length < corners.length ∧
        ∀ n, splitTouchingHoles (n + 1) corners =
          splitTouchingHoles n (corners.take begin ++ corners.drop end_) ++
          splitTouchingHoles n ((corners.drop begin).take (end_ - begin)) := by
  by_cases area : signedArea corners ≤ 0
  · exact Or.inl (fun n => by simp [splitTouchingHoles, area])
  · cases chosen : firstTouch corners with
    | none => exact Or.inl (fun n => by simp [splitTouchingHoles, area, chosen])
    | some pair =>
      obtain ⟨begin, end_⟩ := pair
      obtain ⟨point, before, first, second⟩ := first_touch_returns_equal_vertices corners begin end_ chosen
      have bound : end_ < corners.length := by
        by_cases h : end_ < corners.length
        · exact h
        · simp [List.getElem?_eq_none (by omega : corners.length ≤ end_)] at second
      refine Or.inr ⟨begin, end_, point, before, first, second, ?_, ?_, ?_⟩
      · simp only [List.length_append, List.length_take, List.length_drop]
        omega
      · simp only [List.length_take, List.length_drop]
        omega
      · intro n
        simp [splitTouchingHoles, area, chosen]

def contourBounds (corners : List Cell) : Cell × Cell :=
  let first := corners.head?.getD (0, 0)
  corners.foldl (fun (lo, hi) (x, y) =>
    ((min lo.1 x, min lo.2 y), (max hi.1 x, max hi.2 y))) (first, first)

def oddDepth (own : Cell × Cell) (bounds : List (Cell × Cell)) : Bool :=
  let ((left, top), (right, bottom)) := own
  let count := (bounds.filter fun other =>
    let ((x0, y0), (x1, y1)) := other
    own != other && x0 ≤ left && y0 ≤ top && right ≤ x1 && bottom ≤ y1).length
  count % 2 == 1

def outline (corners : List Cell) (reverseOuter : Bool) : List Cell :=
  let hole := signedArea corners > 0
  let corners := if hole then corners.reverse else corners
  let begin := corners.idxOf (topLeft corners)
  let ordered := corners.drop begin ++ corners.take begin
  let path := (diagonalize (2 * ordered.length) 1 ordered.toArray).toList
  if hole || reverseOuter then path.reverse else path

def rowKey (path : List Cell) : Cell :=
  let (x, y) := topLeft path
  (y, x)

def insertByTopLeft (path : List Cell) : List (List Cell) → List (List Cell)
  | [] => [path]
  | head :: tail =>
    if before (rowKey path) (rowKey head) then path :: head :: tail
    else head :: insertByTopLeft path tail

/-- Finish the traced contours in the order used by RegionToPath. -/
def finishContours (paths : List (List Cell)) : List (List Cell) :=
  let paths := paths.flatMap fun p => splitTouchingHoles p.length p
  let paths := paths.foldl (fun acc path => insertByTopLeft path acc) []
  let bounds := paths.map contourBounds
  (paths.zip bounds).map fun (p, own) => outline p (oddDepth own bounds)

/-- Bounds of a nonempty row-ordered pixel list. -/
def scanBounds (first : Cell) (rest : List Cell) : Cell × Cell :=
  let (x0, x1) := rest.foldl (fun (lo, hi) p => (min lo p.1, max hi p.1)) (first.1, first.1)
  ((x0, first.2), (x1, (rest.getLast?.getD first).2))

def rectangleArea (bounds : Cell × Cell) : Int :=
  (bounds.2.1 - bounds.1.1 + 1) * (bounds.2.2 - bounds.1.2 + 1)

def rectangleCorners (bounds : Cell × Cell) : List Cell :=
  let ((x0, y0), (x1, y1)) := bounds
  [(x0, y0), (x1 + 1, y0), (x1 + 1, y1 + 1), (x0, y1 + 1)]

def toPath (cells : List Cell) : Option (List (List Cell)) :=
  match cells with
  | [] => some [List.replicate 4 (0, 0)]
  | first :: rest => do
    let bounds := scanBounds first rest
    if rectangleArea bounds == cells.length then
      return [rectangleCorners bounds]
    let edges := boundary cells
    let paths ← loops edges.length edges
    return finishContours paths

def insetRegion (own whole : Mask) : Option (List (List Cell)) :=
  toPath (intersection own whole)

theorem empty_region (whole : Mask) (x y : Int) (n : Nat) :
    insetRegion ⟨(x, y), 0, n, 0⟩ whole = some [[(0, 0), (0, 0), (0, 0), (0, 0)]] := by
  have h : (List.range n).flatMap (fun _ : Nat => ([] : List Cell)) = [] := by simp
  simp [insetRegion, intersection, Mask.cells, h, toPath]

/-- The common columns of two overlapping rectangles form one east-first boundary. -/
theorem rectangle_intersection :
    insetRegion ⟨(0, 0), 3, 2, 63⟩ ⟨(1, 0), 3, 2, 63⟩ =
      some [[(1, 0), (3, 0), (3, 2), (1, 2)]] := by
  decide +kernel

/-- Corner-touching inside pixels make separate contours. -/
theorem four_connected :
    insetRegion ⟨(0, 0), 2, 2, 9⟩ ⟨(0, 0), 2, 2, 15⟩ =
      some [[(0, 0), (1, 1), (1, 0)], [(1, 1), (2, 2), (2, 1)]] := by
  decide +kernel

/-- The central hole's contour winds oppositely to the outer contour. -/
theorem hole_reverses_winding :
    insetRegion ⟨(0, 0), 3, 3, 495⟩ ⟨(0, 0), 3, 3, 511⟩ =
      some [[(0, 0), (0, 3), (3, 3), (3, 0)], [(2, 1), (2, 2), (1, 1)]] ∧
      signedArea [(0, 0), (0, 3), (3, 3), (3, 0)] < 0 ∧
      signedArea [(2, 1), (2, 2), (1, 1)] > 0 := by
  decide +kernel

/-- A disjoint island inside another contour's bounds is emitted in reverse order. -/
theorem disjoint_island_inside_bounds :
    insetRegion ⟨(0, 0), 3, 3, 245⟩ ⟨(0, 0), 3, 3, 511⟩ =
      some [[(1, 0), (1, 1), (0, 0)], [(2, 0), (1, 1), (0, 2), (2, 3), (2, 2), (3, 0)]] := by
  decide +kernel

/-- A second enclosing box restores the island's original orientation. -/
theorem double_enclosure_keeps_orientation :
    insetRegion ⟨(0, 0), 5, 5, 33084991⟩ ⟨(0, 0), 5, 5, 33554431⟩ =
      some [[(0, 0), (0, 5), (5, 5), (5, 0)], [(4, 1), (4, 4), (1, 4), (1, 1)],
        [(2, 2), (3, 3), (3, 2)]] := by
  decide +kernel

theorem corner_touching_holes_are_separate :
    insetRegion ⟨(0, 0), 5, 5, 20441820⟩ ⟨(0, 0), 5, 5, 33554431⟩ =
      some [[(2, 0), (1, 1), (0, 3), (0, 5), (4, 3), (5, 0)],
        [(4, 1), (4, 2), (3, 1)], [(3, 2), (3, 3), (2, 2)], [(5, 4), (5, 5), (4, 4)]] := by
  decide +kernel

def mirrors : List Mirror := [
  ⟨"gp.inset-region", fun
    | [ax, ay, aw, ah, a, bx, by_, bw, bh, b] => do
      let own : Mask := ⟨(ax, ay), ← nat aw, ← nat ah, ← nat a⟩
      let whole : Mask := ⟨(bx, by_), ← nat bw, ← nat bh, ← nat b⟩
      let figures ← insetRegion own whole
      pure (figures.flatMap fun pts => [Int.ofNat pts.length] ++ pts.flatMap fun (x, y) => [x, y])
    | _ => none⟩
]

abbrev inRectangle (bounds : Cell × Cell) (p : Cell) : Prop :=
  bounds.1.1 ≤ p.1 ∧ p.1 ≤ bounds.2.1 ∧ bounds.1.2 ≤ p.2 ∧ p.2 ≤ bounds.2.2

private theorem mask_cells_row_order (mask : Mask) :
    mask.cells.Pairwise (fun p q => p.2 ≤ q.2) := by
  rw [Mask.cells, List.pairwise_flatMap]
  constructor
  · intro y _
    apply List.Pairwise.filterMap _ _ List.pairwise_le_range
    intro x x' _ p hp q hq
    split at hp <;> split at hq <;> simp_all
    subst p q
    exact Int.le_refl _
  · apply List.Pairwise.imp _ List.pairwise_le_range
    intro y y' le p hp q hq
    obtain ⟨x, _, atP⟩ := List.mem_filterMap.mp hp
    obtain ⟨x', _, atQ⟩ := List.mem_filterMap.mp hq
    split at atP <;> split at atQ <;> simp_all
    subst p q
    omega

private theorem column_extrema (cells : List Cell) (lo hi : Int) :
    let columns := cells.foldl (fun (a, b) p => (min a p.1, max b p.1)) (lo, hi)
    columns.1 ≤ lo ∧ hi ≤ columns.2 ∧ ∀ p ∈ cells, columns.1 ≤ p.1 ∧ p.1 ≤ columns.2 := by
  induction cells generalizing lo hi with
  | nil => simp
  | cons head tail ih =>
    simp only [List.foldl_cons]
    obtain ⟨hlo, hhi, contains⟩ := ih (min lo head.1) (max hi head.1)
    exact ⟨Int.le_trans hlo (Int.min_le_left _ _), Int.le_trans (Int.le_max_left _ _) hhi,
      fun p mem => by
        rcases List.mem_cons.mp mem with same | later
        · subst p
          exact ⟨Int.le_trans hlo (Int.min_le_right _ _), Int.le_trans (Int.le_max_right _ _) hhi⟩
        · exact contains p later⟩

private theorem row_extrema (first : Cell) (rest : List Cell)
    (ordered : (first :: rest).Pairwise (fun p q => p.2 ≤ q.2))
    (p : Cell) (mem : p ∈ first :: rest) :
    first.2 ≤ p.2 ∧ p.2 ≤ (rest.getLast?.getD first).2 := by
  induction rest generalizing first with
  | nil =>
    have eq : p = first := by simpa using mem
    subst p
    simp
  | cons next tail ih =>
    obtain ⟨before, after⟩ := List.pairwise_cons.mp ordered
    rw [List.getLast?_cons, Option.getD_some]
    rcases List.mem_cons.mp mem with here | later
    · subst p
      have lastMem : (tail.getLast?.getD next) ∈ next :: tail := by
        simpa using (List.getLastD_mem_cons (l := tail) (a := next))
      exact ⟨Int.le_refl _, before _ lastMem⟩
    · exact ⟨before p later, (ih next after later).2⟩

private theorem scan_bounds_contains (first : Cell) (rest : List Cell)
    (ordered : (first :: rest).Pairwise (fun p q => p.2 ≤ q.2))
    (p : Cell) (mem : p ∈ first :: rest) :
    inRectangle (scanBounds first rest) p := by
  obtain ⟨firstLo, firstHi, cols⟩ := column_extrema rest first.1 first.1
  obtain ⟨rowLo, rowHi⟩ := row_extrema first rest ordered p mem
  have column :
      let extent := rest.foldl (fun (lo, hi) q => (min lo q.1, max hi q.1)) (first.1, first.1)
      extent.1 ≤ p.1 ∧ p.1 ≤ extent.2 := by
    rcases List.mem_cons.mp mem with here | later
    · subst p
      exact ⟨firstLo, firstHi⟩
    · exact cols p later
  unfold scanBounds inRectangle
  split
  simp_all

private def rectangleCells (bounds : Cell × Cell) : List Cell :=
  let ((x0, y0), (x1, y1)) := bounds
  (List.range (y1 - y0 + 1).toNat).flatMap fun (b : Nat) =>
    (List.range (x1 - x0 + 1).toNat).map fun (a : Nat) => (x0 + a, y0 + b)

private theorem rectangle_cells_membership (bounds : Cell × Cell) (p : Cell) :
    p ∈ rectangleCells bounds ↔ inRectangle bounds p := by
  rcases bounds with ⟨⟨x0, y0⟩, ⟨x1, y1⟩⟩
  rcases p with ⟨x, y⟩
  simp only [rectangleCells, inRectangle, List.mem_flatMap, List.mem_map, List.mem_range, Prod.mk.injEq]
  constructor
  · rintro ⟨b, hb, a, ha, hax, hby⟩
    omega
  · rintro ⟨hx0, hx1, hy0, hy1⟩
    exact ⟨(y - y0).toNat, by omega, (x - x0).toNat, by omega, by omega, by omega⟩

private theorem constant_lengths (rows : List Nat) (f : Nat → List Cell) (n : Nat)
    (same : ∀ b, (f b).length = n) : (rows.flatMap f).length = rows.length * n := by
  induction rows with
  | nil => simp
  | cons head tail ih =>
    simp [same, ih, Nat.add_mul, Nat.add_comm]

private theorem rectangle_cells_length (bounds : Cell × Cell)
    (xOrder : bounds.1.1 ≤ bounds.2.1) (yOrder : bounds.1.2 ≤ bounds.2.2) :
    ((rectangleCells bounds).length : Int) = rectangleArea bounds := by
  rcases bounds with ⟨⟨x0, y0⟩, ⟨x1, y1⟩⟩
  change x0 ≤ x1 at xOrder
  change y0 ≤ y1 at yOrder
  unfold rectangleCells rectangleArea
  dsimp only
  rw [constant_lengths _ _ (x1 - x0 + 1).toNat (by simp)]
  simp only [List.length_range, Int.natCast_mul]
  rw [Int.toNat_of_nonneg (by omega : 0 ≤ y1 - y0 + 1),
    Int.toNat_of_nonneg (by omega : 0 ≤ x1 - x0 + 1), Int.mul_comm]

/-- A row-ordered mask fills its scan rectangle when their sizes agree. -/
theorem full_scan_rectangle (own whole : Mask) (first : Cell) (rest : List Cell)
    (nonempty : intersection own whole = first :: rest)
    (full : rectangleArea (scanBounds first rest) = ((first :: rest).length : Int)) (p : Cell) :
    p ∈ intersection own whole ↔ inRectangle (scanBounds first rest) p := by
  have ordered : (first :: rest).Pairwise (fun a b => a.2 ≤ b.2) := by
    rw [← nonempty]
    exact (mask_cells_row_order own).filter _
  have firstBounds := scan_bounds_contains first rest ordered first (by simp)
  have inside : ∀ q ∈ first :: rest, inRectangle (scanBounds first rest) q :=
    scan_bounds_contains first rest ordered
  let rectangle := rectangleCells (scanBounds first rest)
  have sameLength : rectangle.length = (first :: rest).length := by
    dsimp [rectangle]
    have size := rectangle_cells_length (scanBounds first rest)
      (Int.le_trans firstBounds.1 firstBounds.2.1) (Int.le_trans firstBounds.2.2.1 firstBounds.2.2.2)
    rw [full] at size
    exact Int.ofNat_inj.mp size
  rw [nonempty]
  refine ⟨inside p, fun covers => ?_⟩
  apply Classical.byContradiction
  intro missing
  have distinct : (first :: rest).Nodup := nonempty ▸ intersection_nodup own whole
  have longer : (p :: first :: rest).Nodup := List.nodup_cons.mpr ⟨missing, distinct⟩
  have included : p :: first :: rest ⊆ rectangle := by
    intro q mem
    apply (rectangle_cells_membership (scanBounds first rest) q).mpr
    rcases List.mem_cons.mp mem with eq | member
    · exact eq ▸ covers
    · exact inside q member
  have le := longer.length_le_of_subset included
  simp only [List.length_cons] at le sameLength
  omega

end Kikizake.GdiPlus.Inset
