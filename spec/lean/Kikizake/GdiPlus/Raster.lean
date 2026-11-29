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

private def settledAt (y : Int) (edges : List Edge) : List Edge :=
  edges.filterMap (edgeAtRow y)

private abbrev readyNow (y : Int) (e : Edge) : Bool := decide (e.start ≤ y)

private theorem sorted_threshold_partition (key : Edge → Int) (x : Int) (edges : List Edge)
    (ordered : edges.Pairwise (fun a b => key a ≤ key b)) :
    edges.takeWhile (fun e => decide (key e ≤ x)) = edges.filter (fun e => decide (key e ≤ x)) ∧
      edges.dropWhile (fun e => decide (key e ≤ x)) = edges.filter (fun e => !decide (key e ≤ x)) := by
  induction edges with
  | nil => exact ⟨rfl, rfl⟩
  | cons head tail ih =>
    obtain ⟨first, tailOrder⟩ := List.pairwise_cons.mp ordered
    by_cases before : key head ≤ x
    · simpa [before] using ih tailOrder
    · have later (e : Edge) (mem : e ∈ tail) : ¬key e ≤ x := by
        have follows := first e mem
        omega
      have noLeft : tail.filter (fun e => decide (key e ≤ x)) = [] := by
        apply List.filter_eq_nil_iff.mpr
        intro e member
        simp [later e member]
      have allRight : tail.filter (fun e => !decide (key e ≤ x)) = tail := by
        apply List.filter_eq_self.mpr
        intro e member
        simp [later e member]
      simpa [before] using And.intro noLeft allRight.symm

private theorem settled_is_ready (edges : List Edge) (y : Int) :
    (edges.filter (readyNow y)).filterMap (edgeAtRow y) = settledAt y edges := by
  simp only [settledAt, List.filterMap_filter]
  apply filtermap_pointwise
  intro e _
  by_cases ready : e.start ≤ y <;> simp [edgeAtRow, readyNow, ready]

private theorem activate_from_pending (y : Int) (pending : List Edge)
    (ordered : pending.Pairwise (fun a b => a.start ≤ b.start)) :
    ((pending.takeWhile (readyNow y)).filter (·.stop > y)).map (fun e => e.skip (y - e.start)) =
      settledAt y pending := by
  rw [(sorted_threshold_partition (·.start) y pending ordered).1, ← settled_is_ready pending y]
  simp only [← List.filterMap_eq_map', List.filterMap_filter]
  apply filtermap_pointwise
  intro e _
  by_cases ready : e.start ≤ y <;> by_cases inRange : y < e.stop <;>
    simp [edgeAtRow, readyNow, ready, inRange]

private def carryToNextRow (y : Int) (active : List Edge) : List Edge :=
  (active.filter (·.stop > y + 1)).map Edge.step

private def validDdaEdge (e : Edge) : Prop :=
  0 < e.down ∧ 0 ≤ e.up ∧ e.up < e.down

private theorem carry_matches_row_skip (edges : List Edge) (y : Int)
    (valid : ∀ e ∈ edges, validDdaEdge e) :
    carryToNextRow y (settledAt y edges) = settledAt (y + 1) (edges.filter (readyNow y)) := by
  simp only [carryToNextRow, settledAt, ← List.filterMap_eq_map', List.filter_filterMap,
    List.filterMap_filterMap, List.filterMap_filter]
  apply filtermap_pointwise
  intro e member
  have ranges := valid e member
  by_cases started : e.start ≤ y
  · by_cases stopped : y + 1 < e.stop
    · have current : y < e.stop := by omega
      have next : e.start ≤ y + 1 := by omega
      simp [edgeAtRow, readyNow, started, current, stopped, next, Option.filter]
      have step := edge_step_after_skip e (y - e.start) ranges.1 ranges.2
      have before : y - e.start + 1 = y + 1 - e.start := by omega
      simpa [Option.filter, Edge.skip, stopped] using congrArg some (step.trans (congrArg e.skip before))
    · by_cases current : y < e.stop <;>
        simp [edgeAtRow, readyNow, started, current, stopped, Option.filter, Edge.skip] <;> omega
  · simp [edgeAtRow, readyNow, started]

private def readyForRow (y : Int) (pending active : List Edge) : List Edge :=
  let now := pending.takeWhile (readyNow y)
  sortBy (·.x) (active ++ (now.filter (·.stop > y)).map (fun e => e.skip (y - e.start)))

private theorem sort_edges_order_content (key : Edge → Int) (edges : List Edge) :
    (sortBy key edges).Pairwise (fun a b => key a ≤ key b) ∧ (sortBy key edges).Perm edges :=
  sorted_fold key edges [] .nil

private theorem ready_from_partition (y : Int) (edges pending active : List Edge) (done : Edge → Bool)
    (pendingOrder : pending.Pairwise (fun a b => a.start ≤ b.start))
    (due : pending.Perm (edges.filter fun e => !(done e)))
    (running : active.Perm (settledAt y (edges.filter done))) :
    (readyForRow y pending active).Perm (settledAt y edges) := by
  dsimp [readyForRow]
  rw [activate_from_pending y pending pendingOrder]
  apply ((sort_edges_order_content (·.x) _).2.trans ((running.append (due.filterMap (edgeAtRow y))).trans ?_))
  unfold settledAt
  rw [← List.filterMap_append]
  exact (List.filter_append_perm done edges).filterMap (edgeAtRow y)

private theorem first_row_matches_skip (edges : List Edge) (y : Int) :
    (readyForRow y (sortBy (·.start) edges) []).Perm (settledAt y edges) := by
  have outline := sort_edges_order_content (·.start) edges
  apply ready_from_partition y edges _ _ (fun _ => false) outline.1
  · have same : (edges.filter (fun _ => !false)) = edges := by
      apply List.filter_eq_self.mpr
      intro _ _
      rfl
    rw [same]
    exact outline.2
  · simp [settledAt]

private theorem carry_ready_matches_skip (edges active : List Edge) (y : Int)
    (valid : ∀ e ∈ edges, validDdaEdge e)
    (positions : active.Perm (settledAt y edges)) :
    (carryToNextRow y active).Perm (settledAt (y + 1) (edges.filter (readyNow y))) := by
  have haveCarry := (positions.filter (fun e => decide (e.stop > y + 1))).map Edge.step
  rw [← carry_matches_row_skip edges y valid]
  exact haveCarry

private theorem pending_after_drop (edges pending : List Edge) (y : Int)
    (ordered : pending.Pairwise (fun a b => a.start ≤ b.start))
    (before : pending.Perm (edges.filter fun e => !(readyNow (y - 1) e))) :
    (pending.dropWhile (readyNow y)).Pairwise (fun a b => a.start ≤ b.start) ∧
      (pending.dropWhile (readyNow y)).Perm (edges.filter fun e => !(readyNow y e)) := by
  rw [(sorted_threshold_partition (·.start) y pending ordered).2]
  refine ⟨ordered.filter _, (before.filter _).trans ?_⟩
  rw [List.filter_filter]
  have test : (fun e : Edge => !readyNow y e && !readyNow (y - 1) e) =
      (fun e => !readyNow y e) := by
    funext e
    unfold readyNow
    by_cases after : y < e.start
    · have earlier : ¬e.start ≤ y - 1 := by omega
      have after' : ¬e.start ≤ y := by omega
      simp [earlier, after']
    · have before' : e.start ≤ y := by omega
      simp [before']
  rw [test]

private theorem prepare_incremental_matches_skip (edges pending active : List Edge) (y : Int)
    (valid : ∀ e ∈ edges, validDdaEdge e)
    (pendingOrder : pending.Pairwise (fun a b => a.start ≤ b.start))
    (due : pending.Perm (edges.filter fun e => !(readyNow (y - 1) e)))
    (running : active.Perm (settledAt y (edges.filter (readyNow (y - 1)))) ) :
    let prepared := readyForRow y pending active
    let later := pending.dropWhile (readyNow y)
    let carried := carryToNextRow y prepared
    prepared.Perm (settledAt y edges) ∧
      later.Pairwise (fun a b => a.start ≤ b.start) ∧
      later.Perm (edges.filter fun e => !(readyNow y e)) ∧
      carried.Perm (settledAt (y + 1) (edges.filter (readyNow y))) := by
  have thisRow := ready_from_partition y edges pending active (readyNow (y - 1)) pendingOrder due running
  have remaining := pending_after_drop edges pending y pendingOrder due
  exact ⟨thisRow, remaining.1, remaining.2, carry_ready_matches_skip edges _ y valid thisRow⟩

private theorem prepare_first_matches_skip (edges : List Edge) (y : Int)
    (valid : ∀ e ∈ edges, validDdaEdge e) :
    let pending := sortBy (·.start) edges
    let prepared := readyForRow y pending []
    let later := pending.dropWhile (readyNow y)
    let carried := carryToNextRow y prepared
    prepared.Perm (settledAt y edges) ∧
      later.Pairwise (fun a b => a.start ≤ b.start) ∧
      later.Perm (edges.filter fun e => !(readyNow y e)) ∧
      carried.Perm (settledAt (y + 1) (edges.filter (readyNow y))) := by
  dsimp only
  have source := sort_edges_order_content (·.start) edges
  have thisRow := first_row_matches_skip edges y
  have drop := (sorted_threshold_partition (·.start) y _ source.1).2
  rw [drop]
  exact ⟨thisRow, source.1.filter _, source.2.filter _,
    carry_ready_matches_skip edges _ y valid thisRow⟩

private def pairColumns : List Int → List (Int × Int)
  | a :: b :: rest => (if b > a then [(a, b)] else []) ++ pairColumns rest
  | _ => []

private theorem alternate_spans_from_columns (act : List Edge) :
    spans false act = pairColumns (act.map (·.x)) := by
  match act with
  | [] => rfl
  | [_] => rfl
  | a :: b :: tail =>
    change (if b.x > a.x then [(a.x, b.x)] else []) ++ spans false tail =
      (if b.x > a.x then [(a.x, b.x)] else []) ++ pairColumns (tail.map (·.x))
    rw [alternate_spans_from_columns tail]
termination_by act.length
decreasing_by
  simp only [List.length_cons]
  omega

private theorem alternate_spans_agree_on_sorted_permutation (a b : List Edge)
    (oa : a.Pairwise (fun u v => u.x ≤ v.x)) (ob : b.Pairwise (fun u v => u.x ≤ v.x))
    (perm : a.Perm b) : spans false a = spans false b := by
  have sortedA := List.pairwise_map.mpr oa
  have sortedB := List.pairwise_map.mpr ob
  have columnEq := List.Perm.eq_of_pairwise (fun _ _ _ _ p q => Int.le_antisymm p q)
    sortedA sortedB (perm.map (·.x))
  rw [alternate_spans_from_columns, alternate_spans_from_columns, columnEq]

private theorem prepared_alternate_spans (pending active edges : List Edge) (y : Int)
    (positions : (readyForRow y pending active).Perm (settledAt y edges)) :
    spans false (readyForRow y pending active) =
      spans false (sortBy (·.x) (settledAt y edges)) := by
  have sorted : (readyForRow y pending active).Pairwise (fun a b => a.x ≤ b.x) :=
    (sort_edges_order_content (·.x) _).1
  have reference := sort_edges_order_content (·.x) (settledAt y edges)
  exact alternate_spans_agree_on_sorted_permutation _ _ sorted reference.1
    (positions.trans reference.2.symm)



private def writeSpans (w sx sy : Nat) (cols y : Int) (intervals : List (Int × Int)) (count : Array Nat) : Array Nat :=
  intervals.foldl (fun c (a, b) =>
    let (a, b) := (max a 0, min b cols)
    (List.range (b - a).toNat).foldl (fun c (k : Nat) =>
      let x := a + (k : Int)
      let i := (y / sy * w + x / sx).toNat
      c.modify i (· + 1)) c) count

private def directAlternateScan (w sx sy : Nat) (cols last : Int) (edges : List Edge) :
    Nat → Int → Array Nat → Array Nat
  | 0, _, count => count
  | fuel + 1, y, count =>
    if y ≥ last then count else
    let intervals := spans false (sortBy (·.x) (settledAt y edges))
    directAlternateScan w sx sy cols last edges fuel (y + 1) (writeSpans w sx sy cols y intervals count)

private theorem incremental_scan_matches_direct (w sx sy : Nat) (cols last : Int)
    (edges : List Edge) (valid : ∀ e ∈ edges, validDdaEdge e) (fuel : Nat)
    (y : Int) (pending active : List Edge) (count : Array Nat)
    (pendingOrder : pending.Pairwise (fun a b => a.start ≤ b.start))
    (due : pending.Perm (edges.filter fun e => !readyNow (y - 1) e))
    (running : active.Perm (settledAt y (edges.filter (readyNow (y - 1))))) :
    rasterize.scan false w sx sy cols last fuel y pending active count =
      directAlternateScan w sx sy cols last edges fuel y count := by
  induction fuel generalizing y pending active count with
  | zero => rfl
  | succ fuel ih =>
    let prepared := readyForRow y pending active
    let later := pending.dropWhile (readyNow y)
    let carried := carryToNextRow y prepared
    change (if y ≥ last then count else rasterize.scan false w sx sy cols last fuel (y + 1)
      later carried (writeSpans w sx sy cols y (spans false prepared) count)) = _
    rw [directAlternateScan]
    by_cases past : y ≥ last
    · simp [past]
    · simp only [ite_eq_right past]
      obtain ⟨positions, ordered', due', carried'⟩ :=
        prepare_incremental_matches_skip edges pending active y valid pendingOrder due running
      have such : (y + 1) - 1 = y := by omega
      have intervals := prepared_alternate_spans pending active edges y positions
      rw [show spans false prepared = _ from intervals]
      exact ih (y + 1) later carried _ ordered'
        (by simpa only [such] using due') (by simpa only [such] using carried')

/-- The incremental Alternate raster scan gives exactly the same buffer as
repositioning every path edge from its original row on each scan line. -/
private theorem first_alternate_scan_matches_direct (w sx sy : Nat) (cols last : Int)
    (edges : List Edge) (valid : ∀ e ∈ edges, validDdaEdge e) (fuel : Nat) (y : Int) (count : Array Nat) :
    rasterize.scan false w sx sy cols last fuel y (sortBy (·.start) edges) [] count =
      directAlternateScan w sx sy cols last edges fuel y count := by
  cases fuel with
  | zero => rfl
  | succ fuel =>
    let pending := sortBy (·.start) edges
    let prepared := readyForRow y pending []
    let later := pending.dropWhile (readyNow y)
    let carried := carryToNextRow y prepared
    change (if y ≥ last then count else rasterize.scan false w sx sy cols last fuel (y + 1)
      later carried (writeSpans w sx sy cols y (spans false prepared) count)) = _
    rw [directAlternateScan]
    by_cases past : y ≥ last
    · simp [past]
    · simp only [ite_eq_right past]
      obtain ⟨positions, ordered', due', carried'⟩ := prepare_first_matches_skip edges y valid
      have such : (y + 1) - 1 = y := by omega
      have intervals := prepared_alternate_spans pending [] edges y positions
      rw [show spans false prepared = _ from intervals]
      exact incremental_scan_matches_direct w sx sy cols last edges valid fuel (y + 1) later carried _
        ordered' (by simpa only [such] using due') (by simpa only [such] using carried')

private theorem grid_edge_valid (a b : Int × Int) (edge : Edge)
    (made : Edge.new (gridPoint a) (gridPoint b) = some edge) : validDdaEdge edge := by
  rcases a with ⟨ax, ay⟩
  rcases b with ⟨bx, by_⟩
  rcases Int.lt_trichotomy ay by_ with below | same | above
  · have found := edge_new_on_pixel_grid ax ay (bx - ax) (by_ - ay) false (by omega)
    have bx' : ax + (bx - ax) = bx := by omega
    have by' : ay + (by_ - ay) = by_ := by omega
    simp only [Bool.false_eq_true, ↓reduceIte, bx', by'] at found
    simp only [gridPoint] at made
    rw [found] at made
    cases made
    have low := Int.emod_nonneg (bx - ax) (by omega : by_ - ay ≠ 0)
    have high := Int.emod_lt_of_pos (bx - ax) (by omega : 0 < by_ - ay)
    simp only [validDdaEdge]
    omega
  · subst by_
    simp [gridPoint, Edge.new] at made
  · have found := edge_new_on_pixel_grid bx by_ (ax - bx) (ay - by_) true (by omega)
    have ax' : bx + (ax - bx) = ax := by omega
    have ay' : by_ + (ay - by_) = ay := by omega
    simp only [↓reduceIte, ax', ay'] at found
    simp only [gridPoint] at made
    rw [found] at made
    cases made
    have low := Int.emod_nonneg (ax - bx) (by omega : ay - by_ ≠ 0)
    have high := Int.emod_lt_of_pos (ax - bx) (by omega : 0 < ay - by_)
    simp only [validDdaEdge]
    omega

private theorem grid_path_edges_valid (paths : List (List (Int × Int))) :
    ∀ e ∈ paths.flatMap (contourEdges gridPoint), validDdaEdge e := by
  intro edge belongs
  obtain ⟨path, _, fromPath⟩ := List.mem_flatMap.mp belongs
  obtain ⟨i, _, made⟩ := List.mem_filterMap.mp fromPath
  exact grid_edge_valid _ _ edge made

private theorem grid_edge_chain_map (first start : Int × Int) (rest : List (Int × Int)) :
    edgeChain id (gridPoint first) (gridPoint start) (rest.map gridPoint) =
      edgeChain gridPoint first start rest := by
  induction rest generalizing start with
  | nil => rfl
  | cons next rest ih =>
    simp only [List.map_cons, edgeChain, id_eq, ih]

private theorem grid_contour_edges_map (path : List (Int × Int)) :
    contourEdges id (path.map gridPoint) = contourEdges gridPoint path := by
  cases path with
  | nil => rfl
  | cons first rest =>
    simp only [List.map_cons, contour_edges_form_chain, grid_edge_chain_map]

/-- Direct Alternate rasterization that evaluates each edge from its first row. -/
def directAlternateGrid (paths : List (List (Int × Int))) (w h : Nat) : Array Nat :=
  let edges := paths.flatMap (contourEdges gridPoint)
  let count := Array.replicate (w * h) 0
  match (edges.map (·.start)).min? with
  | none => count
  | some first =>
    let initial := max first 0
    let last := min ((edges.map (·.stop)).max?.getD initial) (h : Int)
    directAlternateScan w 1 1 w last edges ((last - initial).toNat + 1) initial count

set_option maxHeartbeats 1200000 in
/-- At integer vertices, the actual Alternate rasterizer agrees with independent
row evaluation, including its edge activation, stepping, clipping, and writes. -/
theorem alternate_rasterize_agrees_with_direct_rows (paths : List (List (Int × Int))) (w h : Nat) :
    rasterize (paths.map (·.map gridPoint)) false none w h = directAlternateGrid paths w h := by
  have mapped : (paths.map (·.map gridPoint)).flatMap (contourEdges id) =
      paths.flatMap (contourEdges gridPoint) := by
    rw [List.flatMap_map]
    exact congrArg (fun f => paths.flatMap f) (funext grid_contour_edges_map)
  unfold rasterize directAlternateGrid
  dsimp only
  rw [show (paths.map (·.map gridPoint)).flatMap (contourEdges (fun p => p)) = _ from mapped]
  simp only [Int.natCast_one, Int.mul_one]
  generalize hfirst : ((paths.flatMap (contourEdges gridPoint)).map (·.start)).min? = first
  cases first with
  | none => rfl
  | some first =>
    exact first_alternate_scan_matches_direct _ _ _ _ _ _ (grid_path_edges_valid paths) _ _ _

private def rowWriteIndices (w sx sy : Nat) (cols y : Int) (intervals : List (Int × Int)) : List Nat :=
  intervals.flatMap fun (left, right) =>
    let a := max left 0
    let b := min right cols
    (List.range (b - a).toNat).map fun (k : Nat) =>
      let x := a + (k : Int)
      (y / sy * w + x / sx).toNat

private theorem write_spans_as_indices (w sx sy : Nat) (cols y : Int) (intervals : List (Int × Int)) (count : Array Nat) :
    writeSpans w sx sy cols y intervals count =
      (rowWriteIndices w sx sy cols y intervals).foldl (fun c i => c.modify i (· + 1)) count := by
  induction intervals generalizing count with
  | nil => rfl
  | cons interval rest ih =>
    rcases interval with ⟨left, right⟩
    simp only [writeSpans, rowWriteIndices, List.flatMap_cons, List.foldl_cons, List.foldl_append, List.foldl_map] at ih ⊢
    exact ih _

private theorem incremented_array_count (indices : List Nat) (buffer : Array Nat) (target : Nat)
    (valid : target < buffer.size) :
    ((indices.foldl (fun c i => c.modify i (· + 1)) buffer)[target]?).getD 0 =
      (buffer[target]?).getD 0 + indices.count target := by
  induction indices generalizing buffer with
  | nil => simp
  | cons head rest ih =>
    have nextValid : target < (buffer.modify head (· + 1)).size := by simpa using valid
    rw [List.foldl_cons, ih _ nextValid, Array.getElem?_modify]
    by_cases atTarget : head = target
    · subst head
      simp [List.count_cons_self, getElem?_pos buffer target valid] <;> omega
    · simp [atTarget]

/-- The row writer adds one sample at a buffer position for each clipped span
that emits that position. -/
private theorem write_spans_count_indices (w sx sy : Nat) (cols y : Int) (intervals : List (Int × Int))
    (buffer : Array Nat) (target : Nat) (valid : target < buffer.size) :
    ((writeSpans w sx sy cols y intervals buffer)[target]?).getD 0 =
      (buffer[target]?).getD 0 + (rowWriteIndices w sx sy cols y intervals).count target := by
  rw [write_spans_as_indices, incremented_array_count _ _ _ valid]

private theorem row_index_injective (w r s x z : Nat) (left : x < w) (right : z < w)
    (same : r * w + x = s * w + z) : r = s ∧ x = z := by
  have positive : 0 < w := by omega
  have rowPart (u v : Nat) (small : v < w) : (u * w + v) / w = u := by
    rw [Nat.add_comm, Nat.add_mul_div_right _ _ positive, Nat.div_eq_of_lt small, Nat.zero_add]
  have rows := congrArg (· / w) same
  rw [rowPart r x left, rowPart s z right] at rows
  subst s
  exact ⟨rfl, by omega⟩

private theorem aliased_row_index (w : Nat) (y x : Int) (row : 0 ≤ y) (col : 0 ≤ x) :
    (y * w + x).toNat = y.toNat * w + x.toNat := by
  have width : 0 ≤ (w : Int) := by omega
  rw [Int.toNat_add (Int.mul_nonneg row width) col, Int.toNat_mul row width, Int.toNat_natCast]

private theorem aliased_row_writes (w r x : Nat) (y : Int) (spans : List (Int × Int))
    (row : 0 ≤ y) (inWidth : x < w) :
    r * w + x ∈ rowWriteIndices w 1 1 w y spans ↔
      y = (r : Int) ∧ covers spans x := by
  constructor
  · intro mem
    obtain ⟨⟨left, right⟩, span, pos⟩ := List.mem_flatMap.mp mem
    obtain ⟨k, kRange, same⟩ := List.mem_map.mp pos
    have kInside := List.mem_range.mp kRange
    let col := max left 0 + (k : Int)
    change (y / (1 : Nat) * w + col / (1 : Nat)).toNat = _ at same
    simp only [Int.natCast_one, Int.ediv_one] at same
    have nonnegative : 0 ≤ col := by dsimp [col]; omega
    have ltRight : col < min right (w : Int) := by dsimp [col]; omega
    have colBound : col.toNat < w := by omega
    rw [aliased_row_index w y col row nonnegative] at same
    obtain ⟨ry, cx⟩ := row_index_injective w y.toNat r col.toNat x colBound inWidth same
    have rowEq : y = (r : Int) := by omega
    have colEq : col = (x : Int) := by omega
    refine ⟨rowEq, (left, right), span, ?_, ?_⟩
    · dsimp [col] at colEq
      omega
    · omega
  · rintro ⟨sameRow, ⟨⟨left, right⟩, span, lo, hi⟩⟩
    have lower : max left 0 ≤ (x : Int) := by omega
    have upper : (x : Int) < min right (w : Int) := by omega
    let k := ((x : Int) - max left 0).toNat
    refine List.mem_flatMap.mpr ⟨(left, right), span, List.mem_map.mpr ⟨k, List.mem_range.mpr ?_, ?_⟩⟩
    · dsimp [k]
      omega
    · have coordinate : max left 0 + (k : Int) = x := by dsimp [k]; omega
      change ((y / (1 : Nat)) * w + (max left 0 + (k : Int)) / (1 : Nat)).toNat = _
      simp only [Int.natCast_one, Int.ediv_one, coordinate, sameRow]
      rw [aliased_row_index w (r : Int) (x : Int) (by omega) (by omega)]
      simp

private theorem write_spans_size (w sx sy : Nat) (cols y : Int) (spans : List (Int × Int))
    (buffer : Array Nat) : (writeSpans w sx sy cols y spans buffer).size = buffer.size := by
  rw [write_spans_as_indices]
  generalize rowWriteIndices w sx sy cols y spans = indices
  induction indices generalizing buffer with
  | nil => rfl
  | cons i rest ih => simp [List.foldl_cons, ih]

private def alternateRowSpans (edges : List Edge) (y : Int) : List (Int × Int) :=
  spans false (sortBy (·.x) (settledAt y edges))

private theorem aliased_direct_scan_pixel (w r x : Nat) (edges : List Edge) (last y : Int)
    (fuel : Nat) (buffer : Array Nat) (nonnegative : 0 ≤ y) (inWidth : x < w)
    (inBuffer : r * w + x < buffer.size) :
    ((directAlternateScan w 1 1 w last edges fuel y buffer)[r * w + x]?).getD 0 ≠ 0 ↔
      (buffer[r * w + x]?).getD 0 ≠ 0 ∨
        (y ≤ (r : Int) ∧ (r : Int) < y + fuel ∧ (r : Int) < last ∧
          covers (alternateRowSpans edges r) x) := by
  induction fuel generalizing y buffer with
  | zero =>
    simp [directAlternateScan]
    omega
  | succ fuel ih =>
    rw [directAlternateScan]
    by_cases outside : y ≥ last
    · rw [ite_eq_left outside]
      have noWindow : ¬ (y ≤ (r : Int) ∧ (r : Int) < last) := by omega
      exact ⟨Or.inl, fun h => h.elim id (fun reaches => (noWindow ⟨reaches.1, reaches.2.2.1⟩).elim)⟩
    · rw [ite_eq_right outside]
      let intervals := alternateRowSpans edges y
      let next := writeSpans w 1 1 w y intervals buffer
      change ((directAlternateScan w 1 1 w last edges fuel (y + 1) next)[r * w + x]?).getD 0 ≠ 0 ↔ _
      have nextHasTarget : r * w + x < next.size := by
        rw [show next.size = buffer.size from write_spans_size w 1 1 w y intervals buffer]
        exact inBuffer
      rw [ih (y + 1) next (by omega) nextHasTarget]
      have changed := write_spans_count_indices w 1 1 w y intervals buffer (r * w + x) inBuffer
      change (next[r * w + x]?).getD 0 = _ at changed
      rw [changed]
      have wasPainted :
          (buffer[r * w + x]?).getD 0 + (rowWriteIndices w 1 1 w y intervals).count (r * w + x) ≠ 0 ↔
            (buffer[r * w + x]?).getD 0 ≠ 0 ∨
              0 < (rowWriteIndices w 1 1 w y intervals).count (r * w + x) := by omega
      rw [wasPainted, List.count_pos_iff, aliased_row_writes w r x y intervals nonnegative inWidth]
      have hitHere : (y = (r : Int) ∧ covers intervals x) ↔
          (y = (r : Int) ∧ covers (alternateRowSpans edges r) x) := by
        constructor <;> rintro ⟨eq, hit⟩ <;> subst y <;> exact ⟨rfl, hit⟩
      rw [hitHere]
      constructor
      · rintro ((old | ⟨atRow, covered⟩) | ⟨lower, upper, beforeLast, covered⟩)
        · exact Or.inl old
        · exact Or.inr ⟨by omega, by omega, by omega, covered⟩
        · exact Or.inr ⟨by omega, by omega, beforeLast, covered⟩
      · rintro (old | ⟨lower, upper, beforeLast, covered⟩)
        · exact Or.inl (Or.inl old)
        · by_cases atRow : y = (r : Int)
          · exact Or.inl (Or.inr ⟨atRow, covered⟩)
          · exact Or.inr ⟨by omega, by omega, beforeLast, covered⟩

private theorem row_spans_require_active_edge (winding : Bool) (edges : List Edge) (row col : Int)
    (covered : covers (spans winding (sortBy (·.x) (settledAt row edges))) col) :
    ∃ e ∈ edges, e.start ≤ row ∧ row < e.stop := by
  cases present : settledAt row edges with
  | nil =>
    cases winding <;> simp [present, sortBy, spans, spans.pairs, covers] at covered
  | cons current rest =>
    have member : current ∈ settledAt row edges := by simp [present]
    obtain ⟨e, source, activation⟩ := List.mem_filterMap.mp member
    unfold edgeAtRow at activation
    split at activation
    · exact ⟨e, source, by assumption⟩
    · contradiction

private theorem pixel_index_in_buffer (w h r x : Nat) (inWidth : x < w) (inHeight : r < h) :
    r * w + x < w * h := by
  calc
    r * w + x < r * w + w := Nat.add_lt_add_left inWidth _
    _ = (r + 1) * w := by simp [Nat.add_mul]
    _ ≤ h * w := Nat.mul_le_mul_right w (by omega)
    _ = w * h := Nat.mul_comm _ _

/-- The actual aliased Alternate rasterizer sets a pixel exactly when its
row's clipped spans cover that column. -/
theorem alternate_rasterize_pixel_iff (paths : List (List (Int × Int))) (w h row col : Nat)
    (inWidth : col < w) (inHeight : row < h) :
    ((rasterize (paths.map (·.map gridPoint)) false none w h)[row * w + col]?).getD 0 ≠ 0 ↔
      covers (spans false (sortBy (·.x)
        ((paths.flatMap (contourEdges gridPoint)).filterMap (edgeAtRow row)))) col := by
  rw [alternate_rasterize_agrees_with_direct_rows]
  let edges := paths.flatMap (contourEdges gridPoint)
  let buffer : Array Nat := Array.replicate (w * h) 0
  have indexBound : row * w + col < w * h := pixel_index_in_buffer w h row col inWidth inHeight
  have inBuffer : row * w + col < buffer.size := by simpa [buffer] using indexBound
  have startClear : (buffer[row * w + col]?).getD 0 = 0 := by
    simp [buffer, indexBound]
  change ((directAlternateGrid paths w h)[row * w + col]?).getD 0 ≠ 0 ↔
    covers (alternateRowSpans edges row) col
  unfold directAlternateGrid
  change (((match (edges.map (fun e : Edge => e.start)).min? with
    | none => buffer
    | some first =>
      let initial := max first 0
      let last := min ((edges.map (fun e : Edge => e.stop)).max?.getD initial) (h : Int)
      directAlternateScan w 1 1 w last edges ((last - initial).toNat + 1) initial buffer
    )[row * w + col]?).getD 0 ≠ 0) ↔ covers (alternateRowSpans edges row) col
  cases minimum : (edges.map (fun e : Edge => e.start)).min? with
  | none =>
    simp only [startClear, ne_eq, not_true_eq_false, false_iff]
    intro covered
    obtain ⟨e, member, _⟩ := row_spans_require_active_edge false edges row col covered
    have edgeStart : e.start ∈ edges.map (fun e : Edge => e.start) := List.mem_map.mpr ⟨e, member, rfl⟩
    rw [List.min?_eq_none_iff.mp minimum] at edgeStart
    contradiction
  | some first =>
    let initial := max first 0
    let last := min ((edges.map (fun e : Edge => e.stop)).max?.getD initial) (h : Int)
    let fuel := (last - initial).toNat + 1
    change ((directAlternateScan w 1 1 w last edges fuel initial buffer)[row * w + col]?).getD 0 ≠ 0 ↔ _
    have yNonnegative : 0 ≤ initial := Int.le_max_right _ _
    rw [aliased_direct_scan_pixel w row col edges last initial fuel buffer yNonnegative inWidth inBuffer]
    simp only [startClear, ne_eq, not_true_eq_false, false_or]
    refine ⟨fun reached => reached.2.2.2, fun covered => ?_⟩
    obtain ⟨e, member, activeStart, activeStop⟩ := row_spans_require_active_edge false edges row col covered
    have begins : first ≤ e.start :=
      (List.min?_eq_some_iff.mp minimum).2 _ (List.mem_map.mpr ⟨e, member, rfl⟩)
    have startRow : initial ≤ (row : Int) := by dsimp [initial]; omega
    have endRow : (row : Int) < last := by
      have endMem : e.stop ∈ edges.map (fun e : Edge => e.stop) := List.mem_map.mpr ⟨e, member, rfl⟩
      cases maximum : (edges.map (fun e : Edge => e.stop)).max? with
      | none =>
        rw [List.max?_eq_none_iff.mp maximum] at endMem
        contradiction
      | some final =>
        have ends : e.stop ≤ final := (List.max?_eq_some_iff.mp maximum).2 _ endMem
        dsimp [last]
        rw [maximum]
        simp only [Option.getD_some]
        omega
    have withinFuel : (row : Int) < initial + (fuel : Int) := by dsimp [fuel]; omega
    exact ⟨startRow, withinFuel, endRow, covered⟩
private abbrev WindingState := Int × Int × List (Int × Int)

private def windingStep (state : WindingState) (edge : Edge) : WindingState :=
  let (before, start, drawn) := state
  let after := before + edge.wind
  if before = 0 ∧ after ≠ 0 then (after, edge.x, drawn)
  else if before ≠ 0 ∧ after = 0 ∧ edge.x > start then (after, start, drawn ++ [(start, edge.x)])
  else (after, start, drawn)

private theorem spans_cover_append (left right : List (Int × Int)) (x : Int) :
    covers (left ++ right) x ↔ covers left x ∨ covers right x := by
  constructor
  · rintro ⟨span, mem, h⟩
    rcases List.mem_append.mp mem with a | b
    · exact Or.inl ⟨span, a, h⟩
    · exact Or.inr ⟨span, b, h⟩
  · rintro (⟨span, mem, h⟩ | ⟨span, mem, h⟩)
    · exact ⟨span, List.mem_append_left _ mem, h⟩
    · exact ⟨span, List.mem_append_right _ mem, h⟩

private theorem spans_cover_one (start finish x : Int) :
    covers [(start, finish)] x ↔ start ≤ x ∧ x < finish := by
  simp [covers]

private theorem step_sum (state : WindingState) (edge : Edge) :
    (windingStep state edge).1 = state.1 + edge.wind := by
  rcases state with ⟨sum, start, intervals⟩
  simp only [windingStep]
  split <;> first | rfl | (split <;> rfl)

private theorem fold_sum_winding (edges : List Edge) (state : WindingState) :
    (edges.foldl windingStep state).1 = state.1 + (edges.map (·.wind)).sum := by
  induction edges generalizing state with
  | nil => simp
  | cons edge rest ih =>
    simp only [List.foldl_cons, ih, step_sum, List.map_cons, List.sum_cons]
    omega

private theorem left_step_winding (edge : Edge) (state : WindingState) (x : Int)
    (left : edge.x ≤ x) (opened : state.1 ≠ 0 → state.2.1 ≤ x) :
    (covers (windingStep state edge).2.2 x ↔ covers state.2.2 x) ∧
      ((windingStep state edge).1 ≠ 0 → (windingStep state edge).2.1 ≤ x) := by
  rcases state with ⟨sum, start, intervals⟩
  simp only [windingStep]
  split
  · exact ⟨Iff.rfl, fun _ => left⟩
  · rename_i noOpen
    split
    · rename_i closes
      simp only [spans_cover_append, spans_cover_one]
      refine ⟨⟨?_, Or.inl⟩, ?_⟩
      · intro h
        rcases h with prior | ⟨_, after⟩
        · exact prior
        · omega
      · exact fun nonzero => (nonzero closes.2.1).elim
    · refine ⟨Iff.rfl, ?_⟩
      intro nonzero
      apply opened
      intro sumZero
      exact noOpen ⟨sumZero, nonzero⟩

private def spanOpenAt (x : Int) (state : WindingState) : Prop :=
  covers state.2.2 x ∨ (state.1 ≠ 0 ∧ state.2.1 ≤ x)

private theorem right_step_winding (edge : Edge) (state : WindingState) (x : Int)
    (right : x < edge.x) : spanOpenAt x (windingStep state edge) ↔ spanOpenAt x state := by
  rcases state with ⟨sum, start, intervals⟩
  unfold spanOpenAt
  simp only [windingStep]
  split
  · rename_i opened
    have no : ¬edge.x ≤ x := by omega
    simp [opened.1, no]
  · rename_i noOpen
    split
    · rename_i closed
      simp [spans_cover_append, spans_cover_one, closed.1, closed.2.1, right]
    · rename_i noClose
      constructor
      · intro openNow
        rcases openNow with drawn | ⟨new, startLo⟩
        · exact Or.inl drawn
        · have old : sum ≠ 0 := fun zero => noOpen ⟨zero, new⟩
          exact Or.inr ⟨old, startLo⟩
      · intro openBefore
        rcases openBefore with drawn | ⟨old, startLo⟩
        · exact Or.inl drawn
        · have new : sum + edge.wind ≠ 0 := fun zero => noClose ⟨old, zero, by omega⟩
          exact Or.inr ⟨new, startLo⟩

private theorem fold_winding_left (leftEdges : List Edge) (state : WindingState) (x : Int)
    (left : ∀ e ∈ leftEdges, e.x ≤ x) (opened : state.1 ≠ 0 → state.2.1 ≤ x) :
    (covers (leftEdges.foldl windingStep state).2.2 x ↔ covers state.2.2 x) ∧
      ((leftEdges.foldl windingStep state).1 ≠ 0 → (leftEdges.foldl windingStep state).2.1 ≤ x) := by
  induction leftEdges generalizing state with
  | nil => exact ⟨Iff.rfl, opened⟩
  | cons head tail ih =>
    have step := left_step_winding head state x (left head (by simp)) opened
    have later := ih _ (fun e mem => left e (List.mem_cons_of_mem _ mem)) step.2
    exact ⟨later.1.trans step.1, later.2⟩

private theorem fold_winding_right (suffix : List Edge) (state : WindingState) (x : Int)
    (right : ∀ e ∈ suffix, x < e.x) :
    spanOpenAt x (suffix.foldl windingStep state) ↔ spanOpenAt x state := by
  induction suffix generalizing state with
  | nil => exact Iff.rfl
  | cons head tail ih =>
    have step := right_step_winding head state x (right head (by simp))
    exact (ih _ (fun e mem => right e (List.mem_cons_of_mem _ mem))).trans step

private theorem sum_of_permuted_weights (key : Edge → Int) (a b : List Edge) (perm : a.Perm b) :
    (a.map key).sum = (b.map key).sum := by
  induction perm with
  | nil => rfl
  | cons e _ ih => simp [ih]
  | swap a b rest =>
    simp only [List.map_cons, List.sum_cons]
    omega
  | trans _ _ ih₁ ih₂ => exact ih₁.trans ih₂

private theorem winding_spans_of_sorted_row (edges : List Edge) (x : Int)
    (ordered : edges.Pairwise (fun a b => a.x ≤ b.x)) (balanced : (edges.map (·.wind)).sum = 0) :
    covers (spans true edges) x ↔ ((edges.filter (fun e => decide (e.x ≤ x))).map (·.wind)).sum ≠ 0 := by
  let left := edges.takeWhile (fun e => decide (e.x ≤ x))
  let right := edges.dropWhile (fun e => decide (e.x ≤ x))
  let initial : WindingState := (0, 0, [])
  let between := left.foldl windingStep initial
  have partition := sorted_threshold_partition (·.x) x edges ordered
  have before : ∀ e ∈ left, e.x ≤ x := by
    intro e mem
    have filtered : e ∈ edges.filter (fun e => decide (e.x ≤ x)) := partition.1 ▸ mem
    exact of_decide_eq_true (List.mem_filter.mp filtered).2
  have after : ∀ e ∈ right, x < e.x := by
    intro e mem
    have filtered : e ∈ edges.filter (fun e => !decide (e.x ≤ x)) := partition.2 ▸ mem
    have greater := (List.mem_filter.mp filtered).2
    simpa using greater
  have join : left ++ right = edges := List.takeWhile_append_dropWhile
  have emptyStart : initial.1 ≠ 0 → initial.2.1 ≤ x := fun openNow => (openNow rfl).elim
  have leftState := fold_winding_left left initial x before emptyStart
  have rightState := fold_winding_right right between x after
  have shut : (right.foldl windingStep between).1 = 0 := by
    change (right.foldl windingStep (left.foldl windingStep initial)).1 = _
    rw [← List.foldl_append, join, fold_sum_winding, balanced]
    rfl
  have absent : ¬covers between.2.2 x := by
    intro h
    have earlier := leftState.1.mp h
    simp [initial, covers] at earlier
  have opens : spanOpenAt x between ↔ between.1 ≠ 0 := by
    refine ⟨?_, ?_⟩
    · rintro (h | h)
      · exact (absent h).elim
      · exact h.1
    · intro active
      exact Or.inr ⟨active, leftState.2 active⟩
  change covers (edges.foldl windingStep initial).2.2 x ↔ _
  conv => lhs; rw [← join, List.foldl_append]
  have finalCover : covers (right.foldl windingStep between).2.2 x ↔ between.1 ≠ 0 := by
    have law := rightState.trans opens
    simpa [spanOpenAt, shut] using law
  rw [finalCover]
  change (left.foldl windingStep initial).1 ≠ 0 ↔ _
  rw [fold_sum_winding, show initial.1 = 0 from rfl, Int.zero_add]
  have leftEq : left = edges.filter (fun e => decide (e.x ≤ x)) := partition.1
  simp only [leftEq]

/-- The actual Winding span builder fills precisely the columns where the
prefix of signed crossings is nonzero on a closed row. -/
theorem winding_sorted_span_prefix (edges : List Edge) (x : Int)
    (balanced : (edges.map (·.wind)).sum = 0) :
    covers (spans true (sortBy (·.x) edges)) x ↔
      ((edges.filter (fun e => decide (e.x ≤ x))).map (·.wind)).sum ≠ 0 := by
  have order := sort_edges_order_content (·.x) edges
  have all := sum_of_permuted_weights (·.wind) _ _ order.2
  have signed := sum_of_permuted_weights (·.wind) _ _
    (order.2.filter (fun e => decide (e.x ≤ x)))
  rw [winding_spans_of_sorted_row _ x order.1 (all.trans balanced), signed]

private def scanReady (edges pending active : List Edge) (y : Int) : Prop :=
  (pending = sortBy (·.start) edges ∧ active = []) ∨
    (pending.Pairwise (fun a b => a.start ≤ b.start) ∧
      pending.Perm (edges.filter fun e => !readyNow (y - 1) e) ∧
      active.Perm (settledAt y (edges.filter (readyNow (y - 1)))))

private theorem prepare_ready_winding (edges pending active : List Edge) (y : Int)
    (valid : ∀ e ∈ edges, validDdaEdge e) (ready : scanReady edges pending active y) :
    let prepared := readyForRow y pending active
    let carried := carryToNextRow y prepared
    let later := pending.dropWhile (readyNow y)
    prepared.Perm (settledAt y edges) ∧ scanReady edges later carried (y + 1) := by
  have step := match ready with
    | .inl ⟨hp, ha⟩ => by
      subst pending active
      exact prepare_first_matches_skip edges y valid
    | .inr ⟨ordered, due, running⟩ =>
      prepare_incremental_matches_skip edges pending active y valid ordered due running
  dsimp only at step ⊢
  obtain ⟨current, laterOrder, due, carried⟩ := step
  refine ⟨current, Or.inr ⟨laterOrder, ?_, ?_⟩⟩
  · simpa only [show (y + 1) - 1 = y by omega] using due
  · simpa only [show (y + 1) - 1 = y by omega] using carried

private def windingRowSpans (edges : List Edge) (y : Int) : List (Int × Int) :=
  spans true (sortBy (·.x) (settledAt y edges))

private theorem winding_coverage_permuted_active (edges pending active : List Edge) (y x : Int)
    (balanced : ((settledAt y edges).map (·.wind)).sum = 0)
    (current : (readyForRow y pending active).Perm (settledAt y edges)) :
    covers (spans true (readyForRow y pending active)) x ↔ covers (windingRowSpans edges y) x := by
  have sorted : (readyForRow y pending active).Pairwise (fun a b => a.x ≤ b.x) :=
    (sort_edges_order_content (·.x) _).1
  have total := (sum_of_permuted_weights (·.wind) _ _ current).trans balanced
  have through := sum_of_permuted_weights (·.wind) _ _ (current.filter fun e => decide (e.x ≤ x))
  unfold windingRowSpans
  rw [winding_spans_of_sorted_row _ _ sorted total, winding_sorted_span_prefix _ _ balanced, through]

private theorem aliased_winding_scan_pixel (w r x : Nat) (edges : List Edge) (last y : Int)
    (fuel : Nat) (pending active : List Edge) (buffer : Array Nat)
    (valid : ∀ e ∈ edges, validDdaEdge e) (balanced : ∀ y', ((settledAt y' edges).map (·.wind)).sum = 0)
    (ready : scanReady edges pending active y)
    (nonnegative : 0 ≤ y) (inWidth : x < w) (inBuffer : r * w + x < buffer.size) :
    ((rasterize.scan true w 1 1 w last fuel y pending active buffer)[r * w + x]?).getD 0 ≠ 0 ↔
      (buffer[r * w + x]?).getD 0 ≠ 0 ∨
        (y ≤ (r : Int) ∧ (r : Int) < y + fuel ∧ (r : Int) < last ∧
          covers (windingRowSpans edges r) x) := by
  induction fuel generalizing y pending active buffer with
  | zero =>
    simp [rasterize.scan]
    omega
  | succ fuel ih =>
    let prepared := readyForRow y pending active
    let intervals := spans true prepared
    let later := pending.dropWhile (readyNow y)
    let carried := carryToNextRow y prepared
    let next := writeSpans w 1 1 w y intervals buffer
    change (((if y ≥ last then buffer else rasterize.scan true w 1 1 w last fuel
      (y + 1) later carried next)[r * w + x]?).getD 0 ≠ 0) ↔ _
    by_cases outside : y ≥ last
    · rw [ite_eq_left outside]
      exact ⟨Or.inl, fun h => h.elim id (fun reaches => (by omega : False).elim)⟩
    · rw [ite_eq_right outside]
      have preparedRows := prepare_ready_winding edges pending active y valid ready
      have nextHasTarget : r * w + x < next.size := by
        rw [show next.size = buffer.size from write_spans_size w 1 1 w y intervals buffer]
        exact inBuffer
      rw [ih (y + 1) later carried next preparedRows.2 (by omega) nextHasTarget]
      have changed := write_spans_count_indices w 1 1 w y intervals buffer (r * w + x) inBuffer
      change (next[r * w + x]?).getD 0 = _ at changed
      rw [changed]
      have wasPainted :
          (buffer[r * w + x]?).getD 0 + (rowWriteIndices w 1 1 w y intervals).count (r * w + x) ≠ 0 ↔
            (buffer[r * w + x]?).getD 0 ≠ 0 ∨
              0 < (rowWriteIndices w 1 1 w y intervals).count (r * w + x) := by omega
      rw [wasPainted, List.count_pos_iff, aliased_row_writes w r x y intervals nonnegative inWidth]
      have spans := winding_coverage_permuted_active edges pending active y x (balanced y) preparedRows.1
      have hitHere : (y = (r : Int) ∧ covers intervals x) ↔
          (y = (r : Int) ∧ covers (windingRowSpans edges r) x) := by
        constructor
        · rintro ⟨eq, hit⟩
          exact ⟨eq, eq ▸ spans.mp hit⟩
        · rintro ⟨eq, hit⟩
          exact ⟨eq, spans.mpr (eq.symm ▸ hit)⟩
      rw [hitHere]
      constructor
      · rintro ((old | ⟨atRow, covered⟩) | ⟨lower, upper, beforeLast, covered⟩)
        · exact Or.inl old
        · exact Or.inr ⟨by omega, by omega, by omega, covered⟩
        · exact Or.inr ⟨by omega, by omega, beforeLast, covered⟩
      · rintro (old | ⟨lower, upper, beforeLast, covered⟩)
        · exact Or.inl (Or.inl old)
        · by_cases atRow : y = (r : Int)
          · exact Or.inl (Or.inr ⟨atRow, covered⟩)
          · exact Or.inr ⟨by omega, by omega, beforeLast, covered⟩
set_option maxHeartbeats 1200000 in
/-- The incremental aliased Winding rasterizer covers exactly the nonzero
signed prefixes when every row of the contour has balanced winding. -/
theorem winding_rasterize_pixel_iff (paths : List (List (Int × Int))) (w h row col : Nat)
    (balanced : ∀ y : Int,
      ((((paths.flatMap (contourEdges gridPoint)).filterMap (edgeAtRow y))).map (·.wind)).sum = 0)
    (inWidth : col < w) (inHeight : row < h) :
    ((rasterize (paths.map (·.map gridPoint)) true none w h)[row * w + col]?).getD 0 ≠ 0 ↔
      covers (spans true (sortBy (·.x)
        ((paths.flatMap (contourEdges gridPoint)).filterMap (edgeAtRow row)))) col := by
  let edges := paths.flatMap (contourEdges gridPoint)
  let buffer : Array Nat := Array.replicate (w * h) 0
  have indexBound : row * w + col < w * h := pixel_index_in_buffer w h row col inWidth inHeight
  have inBuffer : row * w + col < buffer.size := by simpa [buffer] using indexBound
  have startClear : (buffer[row * w + col]?).getD 0 = 0 := by simp [buffer, indexBound]
  have mapped : (paths.map (·.map gridPoint)).flatMap (contourEdges id) = edges := by
    rw [List.flatMap_map]
    exact congrArg (fun f => paths.flatMap f) (funext grid_contour_edges_map)
  unfold rasterize
  dsimp only
  rw [show (paths.map (·.map gridPoint)).flatMap (contourEdges (fun p => p)) = edges from mapped]
  simp only [Int.natCast_one, Int.mul_one]
  change (((match (edges.map (fun e : Edge => e.start)).min? with
    | none => buffer
    | some first =>
      let initial := max first 0
      let last := min ((edges.map (fun e : Edge => e.stop)).max?.getD initial) (h : Int)
      rasterize.scan true w 1 1 w last ((last - initial).toNat + 1) initial (sortBy (·.start) edges) [] buffer
    )[row * w + col]?).getD 0 ≠ 0) ↔ covers (windingRowSpans edges row) col
  cases minimum : (edges.map (fun e : Edge => e.start)).min? with
  | none =>
    simp only [startClear, ne_eq, not_true_eq_false, false_iff]
    intro covered
    obtain ⟨e, member, _⟩ := row_spans_require_active_edge true edges row col covered
    have edgeStart : e.start ∈ edges.map (·.start) := List.mem_map.mpr ⟨e, member, rfl⟩
    rw [List.min?_eq_none_iff.mp minimum] at edgeStart
    contradiction
  | some first =>
    let initial := max first 0
    let last := min ((edges.map (fun e : Edge => e.stop)).max?.getD initial) (h : Int)
    let fuel := (last - initial).toNat + 1
    let pending := sortBy (·.start) edges
    change ((rasterize.scan true w 1 1 w last fuel initial pending [] buffer)[row * w + col]?).getD 0 ≠ 0 ↔ _
    have nonnegative : 0 ≤ initial := Int.le_max_right _ _
    rw [aliased_winding_scan_pixel w row col edges last initial fuel pending [] buffer
      (grid_path_edges_valid paths) balanced (Or.inl ⟨rfl, rfl⟩) nonnegative inWidth inBuffer]
    simp only [startClear, ne_eq, not_true_eq_false, false_or]
    refine ⟨fun reached => reached.2.2.2, fun covered => ?_⟩
    obtain ⟨e, member, activeStart, activeStop⟩ := row_spans_require_active_edge true edges row col covered
    have begins : first ≤ e.start :=
      (List.min?_eq_some_iff.mp minimum).2 _ (List.mem_map.mpr ⟨e, member, rfl⟩)
    have startRow : initial ≤ (row : Int) := by dsimp [initial]; omega
    have endRow : (row : Int) < last := by
      have endMem : e.stop ∈ edges.map (·.stop) := List.mem_map.mpr ⟨e, member, rfl⟩
      cases maximum : (edges.map (fun e : Edge => e.stop)).max? with
      | none =>
        rw [List.max?_eq_none_iff.mp maximum] at endMem
        contradiction
      | some final =>
        have ends : e.stop ≤ final := (List.max?_eq_some_iff.mp maximum).2 _ endMem
        dsimp [last]
        rw [maximum]
        simp only [Option.getD_some]
        omega
    have withinFuel : (row : Int) < initial + (fuel : Int) := by dsimp [fuel]; omega
    exact ⟨startRow, withinFuel, endRow, covered⟩
end Kikizake.GdiPlus.Raster
