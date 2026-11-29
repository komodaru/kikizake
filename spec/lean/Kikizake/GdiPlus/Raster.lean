import Kikizake.GdiPlus.Flatten
/-! GDI+'s scan converter (spec/gdiplus.txt GP.RASTER.FILL) as src/model/gppath.rs `fill` computes
it: `device` the world to device matrix (a half pixel offset in its translation) times 16, the
figures through it ceiled to 28.4 and their Beziers flattened (GdiPlus.Flatten `enumFig`), each
figure closed into edges (`Edge.new`: the first row ceiled, x ceiled and stepped by an exact
integer DDA), scanned row by row with Alternate or Winding, aliased or on a lattice of 8 x n
subsamples (`rasterize`); mirror `gp.fill`. -/
namespace Kikizake.GdiPlus.Raster
open Kikizake.Float
open Kikizake.GdiPlus.Matrix
open Kikizake.GdiPlus.Flatten

private abbrev F := F32.fmt

/-- an edge: its x and error at the current row, the steps, its rows start .. end (exclusive),
its winding -/
structure Edge where
  x : Int
  dx : Int
  err : Int
  up : Int
  down : Int
  start : Int
  stop : Int
  wind : Int

/-- the DDA's first steps to row sy's next 1/16: the error and x after k of them -/
def lead : Nat → Int → Int → Int → Int → Int → Int × Int
  | 0, err, x, _, _, _ => (err, x)
  | k + 1, err, x, q, rest, dy =>
    let err := err + rest
    if err ≥ 0 then lead k (err - dy) (x + q + 1) q rest dy else lead k err (x + q) q rest dy

/-- Edge::new: an edge from p0 to p1 (lattice units of 1/16 of a row), none when it crosses no
row -/
def Edge.new (p0 p1 : Int × Int) : Option Edge :=
  let (x0, y0) := p0
  let (x1, y1) := p1
  let (wind, sx, sy, dx, dy, ys, ye) :=
    if y1 - y0 ≥ 0 then ((1 : Int), x0, y0, x1 - x0, y1 - y0, (y0 + 15) / 16, (y1 + 15) / 16)
    else (-1, x1, y1, x0 - x1, y0 - y1, (y1 + 15) / 16, (y0 + 15) / 16)
  if ye ≤ ys then none else
  let q := dx / dy
  let rest := dx % dy
  let f := sy % 16
  let (err, x) := if f ≠ 0 then lead (16 - f).toNat (-1) sx q rest dy else (-1, sx)
  let f := x % 16
  let (err, x) := if f ≠ 0 then (err - (16 - f) * dy, x + 15) else (err, x)
  some ⟨x / 16, q, err / 16, rest, dy, ys, ye, wind⟩

/-- k rows down at once -/
def Edge.skip (e : Edge) (k : Int) : Edge :=
  let v := e.err + e.up * k
  let carries := (v + e.down) / e.down
  { e with x := e.x + e.dx * k + carries, err := v - carries * e.down }

/-- one row down -/
def Edge.step (e : Edge) : Edge :=
  let x := e.x + e.dx
  let err := e.err + e.up
  if err ≥ 0 then { e with x := x + 1, err := err - e.down } else { e with x := x, err := err }

theorem edge_skip_add (e : Edge) (a b : Int) (h : e.down ≠ 0) :
    (e.skip a).skip b = e.skip (a + b) := by
  cases e with
  | mk x dx err up down start stop wind =>
    change down ≠ 0 at h
    let c := (err + up * a + down) / down
    have numerator : err + up * a - c * down + up * b + down =
        err + up * (a + b) + down - c * down := by
      rw [Int.mul_add]
      omega
    have carry : (err + up * a - c * down + up * b + down) / down =
        (err + up * (a + b) + down) / down - c := by
      rw [numerator, Int.sub_mul_ediv_right _ _ h]
    simp only [Edge.skip, Edge.mk.injEq, true_and, and_true]
    rw [show (err + up * a + down) / down = c from rfl, carry]
    constructor
    · simp only [Int.mul_add]
      omega
    · simp only [Int.mul_add, Int.sub_mul]
      omega

private theorem edge_step_eq_skip_one (e : Edge) (h : 0 < e.down)
    (errRange : -e.down ≤ e.err ∧ e.err < 0) (upRange : 0 ≤ e.up ∧ e.up < e.down) :
    e.step = e.skip 1 := by
  by_cases carry : 0 ≤ e.err + e.up
  · have div := Int.ediv_eq_zero_of_lt carry (show e.err + e.up < e.down by omega)
    have hne : e.down ≠ 0 := by omega
    have plus := Int.add_mul_ediv_right (e.err + e.up) 1 hne
    simp [div] at plus
    simp [Edge.step, Edge.skip, carry, plus]
  · have div : (e.err + e.up + e.down) / e.down = 0 := Int.ediv_eq_zero_of_lt (by omega) (by omega)
    simp [Edge.step, Edge.skip, carry, div]

/-- Once an edge is active, its per-row step agrees with jumping to the next row. -/
theorem edge_step_after_skip (e : Edge) (row : Int) (h : 0 < e.down)
    (upRange : 0 ≤ e.up ∧ e.up < e.down) :
    (e.skip row).step = e.skip (row + 1) := by
  let v := e.err + e.up * row + e.down
  have hne : e.down ≠ 0 := by omega
  have split := Int.emod_add_ediv_mul v e.down
  have errEq : (e.skip row).err = v % e.down - e.down := by
    change e.err + e.up * row - v / e.down * e.down = _
    dsimp only [v] at split ⊢
    omega
  have errRange : -e.down ≤ (e.skip row).err ∧ (e.skip row).err < 0 := by
    rw [errEq]
    have nonneg := Int.emod_nonneg v hne
    have small := Int.emod_lt_of_pos v h
    omega
  rw [edge_step_eq_skip_one (e.skip row) h errRange upRange, edge_skip_add e row 1 hne]

private theorem edge_new_on_pixel_grid (x y dx dy : Int) (reverse : Bool) (h : 0 < dy) :
    let a := (16 * x, 16 * y)
    let b := (16 * (x + dx), 16 * (y + dy))
    Edge.new (if reverse then b else a) (if reverse then a else b) =
      some ⟨x, dx / dy, -1, 16 * (dx % dy), 16 * dy, y, y + dy, if reverse then -1 else 1⟩ := by
  have hdx : 16 * (x + dx) - 16 * x = 16 * dx := by omega
  have hdy : 16 * (y + dy) - 16 * y = 16 * dy := by omega
  have hdir : 0 ≤ 16 * dy := by omega
  have hfirst : (16 * y + 15) / 16 = y := by omega
  have hlast : (16 * (y + dy) + 15) / 16 = y + dy := by omega
  have hrows : ¬ y + dy ≤ y := by omega
  cases reverse <;>
    simp [Edge.new, hdx, hdy, hdir, hfirst, hlast, hrows, Int.mul_emod_mul_of_pos]

/-- The aliased crossing of an edge at a row. Rows outside its half-open range
have no crossing. The rasterizer uses the same skip when activating an edge. -/
def pixelGridCrossing (a b : Int × Int) (row : Int) : Option (Int × Int) := do
  let edge ← Edge.new (16 * a.1, 16 * a.2) (16 * b.1, 16 * b.2)
  if edge.start ≤ row ∧ row < edge.stop then
    some ((edge.skip (row - edge.start)).x, edge.wind)
  else none

theorem pixel_grid_crossing_horizontal (x x' y row : Int) :
    pixelGridCrossing (x, y) (x', y) row = none := by
  simp [pixelGridCrossing, Edge.new]

/-- On integer vertices the DDA gives the exact ceiling of the line's crossing.
Reversing the edge changes the winding sign. -/
theorem pixel_grid_crossing_exact (x y dx dy row : Int) (reverse : Bool) (h : 0 < dy) :
    let a := (x, y)
    let b := (x + dx, y + dy)
    pixelGridCrossing (if reverse then b else a) (if reverse then a else b) row =
      if y ≤ row ∧ row < y + dy then
        some (x + (dx * (row - y) + dy - 1) / dy, if reverse then -1 else 1)
      else none := by
  dsimp only
  have hne : dy ≠ 0 := by omega
  have grid := edge_new_on_pixel_grid x y dx dy reverse h
  dsimp only at grid
  unfold pixelGridCrossing
  cases reverse <;> simp only [Bool.false_eq_true, ↓reduceIte] at grid ⊢ <;>
    rw [grid] <;> simp [Option.bind]
  all_goals
    split
    · congr 2
      let k := row - y
      have scaled : (-1 + 16 * (dx % dy) * k + 16 * dy) / (16 * dy) =
          (dx % dy * k + dy - 1) / dy := by
        rw [Int.ediv_mul_of_nonneg (by decide : 0 ≤ (16 : Int))]
        have step : (-1 + 16 * (dx % dy) * k + 16 * dy) / 16 = dx % dy * k + dy - 1 := by
          rw [Int.mul_assoc]
          omega
        rw [step]
      change x + dx / dy * k + (-1 + 16 * (dx % dy) * k + 16 * dy) / (16 * dy) = _
      rw [scaled]
      have reassemble : dx % dy * k + dy - 1 + (dx / dy * k) * dy = dx * k + dy - 1 := by
        have parts := congrArg (fun v : Int => v * k) (Int.emod_add_ediv_mul dx dy)
        simp only [Int.add_mul, Int.mul_assoc] at parts ⊢
        rw [Int.mul_comm k dy]
        omega
      rw [← reassemble, Int.add_mul_ediv_right _ _ hne]
      omega
    · rfl

/-- the spans of a row's active edges (sorted by x): Alternate between pairs, Winding where the sum
is nonzero -/
def spans (winding : Bool) (act : List Edge) : List (Int × Int) :=
  if !winding then
    let rec pairs : List Edge → List (Int × Int)
      | a :: b :: rest => (if b.x > a.x then [(a.x, b.x)] else []) ++ pairs rest
      | _ => []
    pairs act
  else
    (act.foldl (fun (acc : Int × Int × List (Int × Int)) e =>
      let (sum, frm, out) := acc
      let was := sum
      let sum := sum + e.wind
      if was = 0 ∧ sum ≠ 0 then (sum, e.x, out)
      else if was ≠ 0 ∧ sum = 0 ∧ e.x > frm then (sum, frm, out ++ [(frm, e.x)])
      else (sum, frm, out)) (0, 0, [])).2.2

/-- a stable sort by key (equal keys in their order), as Rust's sort_by_key -/
def insertBy (key : Edge → Int) (x : Edge) : List Edge → List Edge
  | [] => [x]
  | y :: ys => if key y ≤ key x then y :: insertBy key x ys else x :: y :: ys
def sortBy (key : Edge → Int) (l : List Edge) : List Edge := l.foldl (fun acc x => insertBy key x acc) []

def covers (xs : List (Int × Int)) (x : Int) : Prop :=
  ∃ span ∈ xs, span.1 ≤ x ∧ x < span.2

private theorem no_crossings_before_leftmost (act : List Edge) (x : Int)
    (after : ∀ e ∈ act, x < e.x) : act.countP (fun e => decide (e.x ≤ x)) = 0 := by
  induction act with
  | nil => rfl
  | cons e rest ih =>
    have later := after e (by simp)
    have tail := ih (fun b member => after b (List.mem_cons_of_mem _ member))
    simp [show ¬e.x ≤ x from by omega, tail]

private theorem alternate_span_parity (act : List Edge) (x : Int)
    (ordered : act.Pairwise (fun a b => a.x ≤ b.x)) (paired : act.length % 2 = 0) :
    covers (spans false act) x ↔ act.countP (fun e => decide (e.x ≤ x)) % 2 = 1 := by
  match act with
  | [] => simp [spans, spans.pairs, covers]
  | [_] => simp at paired
  | a :: b :: rest =>
    obtain ⟨aBefore, restOrder⟩ := List.pairwise_cons.mp ordered
    obtain ⟨bBefore, tailOrder⟩ := List.pairwise_cons.mp restOrder
    have ab : a.x ≤ b.x := aBefore b (by simp)
    have evenTail : rest.length % 2 = 0 := by
      simp only [List.length_cons] at paired
      omega
    have recovers := alternate_span_parity rest x tailOrder evenTail
    have spanStep : spans false (a :: b :: rest) =
        (if b.x > a.x then [(a.x, b.x)] else []) ++ spans false rest := by
      rfl
    rw [spanStep]
    have cover : covers ((if b.x > a.x then [(a.x, b.x)] else []) ++ spans false rest) x ↔
        (a.x ≤ x ∧ x < b.x) ∨ covers (spans false rest) x := by
      by_cases nonempty : b.x > a.x
      · simp [covers, nonempty]
      · have empty : ¬(a.x ≤ x ∧ x < b.x) := by omega
        simp [nonempty, empty]
    rw [cover, recovers]
    by_cases afterB : b.x ≤ x
    · have afterA : a.x ≤ x := Int.le_trans ab afterB
      simp [afterA, afterB]
      omega
    · have noTail := no_crossings_before_leftmost rest x (fun e mem => by
        have le := bBefore e mem
        omega)
      by_cases afterA : a.x ≤ x <;> simp [afterA, afterB, noTail] <;> omega

termination_by act.length
decreasing_by
  simp only [List.length_cons]
  omega


private theorem insert_edge_perm (key : Edge → Int) (edge : Edge) (edges : List Edge) :
    (insertBy key edge edges).Perm (edge :: edges) := by
  induction edges with
  | nil => exact .refl _
  | cons head tail ih =>
    simp only [insertBy]
    split
    · exact (ih.cons head).trans (.swap edge head tail)
    · exact .refl _

private theorem insert_edge_ordered (key : Edge → Int) (edge : Edge) (edges : List Edge)
    (sorted : edges.Pairwise (fun a b => key a ≤ key b)) :
    (insertBy key edge edges).Pairwise (fun a b => key a ≤ key b) := by
  induction edges with
  | nil => simp [insertBy]
  | cons head tail ih =>
    obtain ⟨first, rest⟩ := List.pairwise_cons.mp sorted
    simp only [insertBy]
    split
    · rename_i early
      refine List.pairwise_cons.mpr ⟨fun e mem => ?_, ih rest⟩
      rcases List.mem_cons.mp ((insert_edge_perm key edge tail).mem_iff.mp mem) with eq | later
      · simpa [eq] using early
      · exact first e later
    · rename_i late
      refine List.pairwise_cons.mpr ⟨fun e mem => ?_, sorted⟩
      rcases List.mem_cons.mp mem with eq | later
      · subst e
        omega
      · have he := first e later
        omega

private theorem sorted_fold (key : Edge → Int) (input acc : List Edge)
    (ordered : acc.Pairwise (fun a b => key a ≤ key b)) :
    (input.foldl (fun a e => insertBy key e a) acc).Pairwise (fun a b => key a ≤ key b) ∧
    (input.foldl (fun a e => insertBy key e a) acc).Perm (acc ++ input) := by
  induction input generalizing acc with
  | nil => simpa using ordered
  | cons e rest ih =>
    simp only [List.foldl_cons]
    obtain ⟨sorted, contents⟩ := ih _ (insert_edge_ordered key e acc ordered)
    exact ⟨sorted, contents.trans (((insert_edge_perm key e acc).append_right rest).trans List.perm_middle.symm)⟩

/-- Alternate spans of an even row cover exactly the columns with odd crossing parity. -/
theorem alternate_sorted_span_parity (edges : List Edge) (x : Int) (paired : edges.length % 2 = 0) :
    covers (spans false (sortBy (·.x) edges)) x ↔ edges.countP (fun e => decide (e.x ≤ x)) % 2 = 1 := by
  obtain ⟨ordered, contents⟩ := sorted_fold (·.x) edges [] .nil
  change (sortBy (·.x) edges).Pairwise (fun a b => a.x ≤ b.x) at ordered
  have perm : (sortBy (·.x) edges).Perm edges := contents
  have paired' : (sortBy (·.x) edges).length % 2 = 0 := by rwa [perm.length_eq]
  rw [alternate_span_parity _ x ordered paired', perm.countP_eq]


/-- Create a figure's closed sequence of edges in its scan lattice. -/
def contourEdges (lattice : Int × Int → Int × Int) (f : List (Int × Int)) : List Edge :=
  let n := f.length
  (List.range n).filterMap fun i => Edge.new (lattice (f.getD i (0, 0))) (lattice (f.getD ((i + 1) % n) (0, 0)))

/-- Evaluate an edge on a particular row if its half-open row range contains it. -/
def edgeAtRow (row : Int) (e : Edge) : Option Edge :=
  if e.start ≤ row ∧ row < e.stop then some (e.skip (row - e.start)) else none

def gridPoint (p : Int × Int) : Int × Int := (16 * p.1, 16 * p.2)

private theorem wrapped_next_vertex {α : Type} (first fallback : α) (tail : List α) (i : Nat)
    (bounded : i < tail.length + 1) :
    (first :: tail).getD ((i + 1) % (tail.length + 1)) fallback = tail.getD i first := by
  by_cases beforeLast : i < tail.length
  · rw [Nat.mod_eq_of_lt (by omega : i + 1 < tail.length + 1), List.getD_cons_succ]
    rw [← List.getElem_eq_getD (h := beforeLast) fallback, ← List.getElem_eq_getD (h := beforeLast) first]
  · have last : i = tail.length := by omega
    subst i
    simp [List.getD_eq_getElem?_getD]

private theorem filtermap_pointwise {α β : Type} (xs : List α) (f g : α → Option β)
    (agree : ∀ i ∈ xs, f i = g i) : xs.filterMap f = xs.filterMap g := by
  induction xs with
  | nil => rfl
  | cons head tail ih =>
    simp only [List.filterMap_cons, agree head (by simp), ih (fun i mem => agree i (List.mem_cons_of_mem _ mem))]

/-- Expose the first edge without changing the indexed, modulo-closing
enumeration used by the rasterizer. -/
private theorem contour_edges_follow_vertices (lattice : Int × Int → Int × Int)
    (first : Int × Int) (tail : List (Int × Int)) :
    contourEdges lattice (first :: tail) =
      (List.range (tail.length + 1)).filterMap fun i =>
        Edge.new (lattice ((first :: tail).getD i (0, 0))) (lattice (tail.getD i first)) := by
  unfold contourEdges
  simp only [List.length_cons]
  apply filtermap_pointwise
  intro i member
  rw [wrapped_next_vertex first (0, 0) tail i (List.mem_range.mp member)]

theorem grid_edge_row_crossing (row : Int) (a b : Int × Int) :
    ((Edge.new (gridPoint a) (gridPoint b)).bind (edgeAtRow row)).map (fun e => (e.x, e.wind)) =
      pixelGridCrossing a b row := by
  unfold gridPoint pixelGridCrossing
  cases made : Edge.new (16 * a.1, 16 * a.2) (16 * b.1, 16 * b.2) with
  | none => rfl
  | some edge =>
    by_cases active : edge.start ≤ row ∧ row < edge.stop <;>
      simp [Option.bind, edgeAtRow, active, Edge.skip]

def edgeChain (lattice : Int × Int → Int × Int) (finish : Int × Int) :
    Int × Int → List (Int × Int) → List Edge
  | a, [] => (Edge.new (lattice a) (lattice finish)).toList
  | a, b :: rest => (Edge.new (lattice a) (lattice b)).toList ++ edgeChain lattice finish b rest

private theorem indexed_edges_form_chain (lattice : Int × Int → Int × Int)
    (finish start : Int × Int) (tail : List (Int × Int)) :
    ((List.range (tail.length + 1)).filterMap fun i =>
      Edge.new (lattice ((start :: tail).getD i (0, 0))) (lattice (tail.getD i finish))) =
      edgeChain lattice finish start tail := by
  induction tail generalizing start with
  | nil =>
    cases made : Edge.new (lattice start) (lattice finish) <;> simp [edgeChain, made]
  | cons next tail ih =>
    rw [List.range_succ_eq_map]
    simp only [List.filterMap_cons, List.getD_cons_zero, List.filterMap_map,
      Function.comp_def, Nat.succ_eq_add_one, List.getD_cons_succ, List.length_cons, edgeChain]
    rw [ih next]
    cases made : Edge.new (lattice start) (lattice next) <;> rfl

/-- The indexed edge builder walks each adjacent segment and then closes to the first vertex. -/
theorem contour_edges_form_chain (lattice : Int × Int → Int × Int) (first : Int × Int)
    (tail : List (Int × Int)) :
    contourEdges lattice (first :: tail) = edgeChain lattice first first tail := by
  rw [contour_edges_follow_vertices, indexed_edges_form_chain]
/-- RasterizePath: each pixel's count of covered samples (1 a pixel aliased, 8 x n antialiased) -/
def rasterize (figs : List (List (Int × Int))) (winding : Bool) (rows : Option Nat) (w h : Nat) : Array Nat :=
  let lattice (p : Int × Int) : Int × Int := match rows with
    | none => p
    | some n => (p.1 * 8 + 0x40, (p.2 + 8) * 2 ^ (Nat.log2 n))
  let edges := figs.flatMap (contourEdges lattice)
  let (sx, sy) : Nat × Nat := match rows with | none => (1, 1) | some n => (8, n)
  let cols : Int := w * sx
  let lines : Int := h * sy
  let count0 : Array Nat := Array.replicate (w * h) 0
  match edges.map (·.start) |>.min? with
  | none => count0
  | some first =>
    let first := max first 0
    let last := min ((edges.map (·.stop)).max?.getD first) lines
    let pending := sortBy (·.start) edges
    let rec scan (fuel : Nat) (y : Int) (pending act : List Edge) (count : Array Nat) : Array Nat :=
      match fuel with
      | 0 => count
      | fuel + 1 =>
        if y ≥ last then count else
        let now := pending.takeWhile (·.start ≤ y)
        let pending := pending.dropWhile (·.start ≤ y)
        let act := act ++ (now.filter (·.stop > y)).map (fun e => e.skip (y - e.start))
        let act := sortBy (·.x) act
        let count := (spans winding act).foldl (fun c (a, b) =>
          let (a, b) := (max a 0, min b cols)
          (List.range (b - a).toNat).foldl (fun c (k : Nat) =>
            let x := a + (k : Int)
            let i := (y / sy * w + x / sx).toNat
            c.modify i (· + 1)) c) count
        let act := (act.filter (·.stop > y + 1)).map Edge.step
        scan fuel (y + 1) pending act count
    scan ((last - first).toNat + 1) first pending [] count0

/-- the device matrix: the world transform (or the identity), a half pixel offset its translation
less 1/2, times 16 -/
def device (r : Ops) (world : Option (List Nat)) (halfOffset : Bool) : List Nat :=
  let m := world.getD [one, 0, 0, one, 0, 0]
  let m := if halfOffset then m.set 4 (r.add (m.getD 4 0) 0xbf000000) |>.set 5 (r.add (m.getD 5 0) 0xbf000000) else m
  m.map (r.mul · k16)

/-- GP.RASTER.FILL: a path filled; none for a Bezier cut short -/
def fill (r : Ops) (ps : List Pt) (world : Option (List Nat)) (winding : Bool) (rows : Option Nat) (halfOffset : Bool) (w h : Nat) : Option (Array Nat) := do
  let m := device r world halfOffset
  let figs ← (figures ps).mapM (enumFig r m)
  pure (rasterize figs winding rows w h)

/-- GP.RASTER.FILL: the square (1, 1) - (3, 3) aliased covers its 4 pixels; antialiased 8 x 4, the
lattice half a pixel over, the square (0.5, 0.5) - (1.5, 1.5) covers all 32 samples of pixel (1, 1); a square and the
same square reversed cancel under Winding and pair off under Alternate -/
theorem squares :
    rasterize [[(16, 16), (48, 16), (48, 48), (16, 48)]] false none 4 4 =
      #[0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0] ∧
    rasterize [[(8, 8), (24, 8), (24, 24), (8, 24)]] true (some 4) 2 2 = #[0, 0, 0, 32] ∧
    rasterize [[(0, 0), (32, 0), (32, 32), (0, 32)], [(0, 0), (0, 32), (32, 32), (32, 0)]] true none 2 2 = #[0, 0, 0, 0] ∧
    rasterize [[(0, 0), (32, 0), (32, 32), (0, 32)], [(0, 0), (0, 32), (32, 32), (32, 0)]] false none 2 2 = #[0, 0, 0, 0] := by
  decide +kernel

private def pts : List Int → Option (List Pt)
  | [] => some []
  | x :: y :: t :: rest => do pure (⟨← nat x, ← nat y, (← nat t) % 128, (← nat t) ≥ 128⟩ :: (← pts rest))
  | _ => none

def mirrors : List Mirror := [
  ⟨"gp.fill", fun
    | d :: half :: hasM :: a :: b :: c :: e :: f :: g :: wind :: rows :: w :: h :: rest => do
      let m ← if hasM = 0 then pure none else some <$> [a, b, c, e, f, g].mapM nat
      let rows ← if rows = 0 then pure none else some <$> nat rows
      match fill (ops (d != 0)) (← pts rest) m (wind != 0) rows (half != 0) (← nat w) (← nat h) with
      | none => pure [-1]
      | some cov => pure (cov.toList.map fun (v : Nat) => (v : Int))
    | _ => none⟩
]

end Kikizake.GdiPlus.Raster
