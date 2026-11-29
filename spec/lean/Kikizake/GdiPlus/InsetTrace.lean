import Kikizake.GdiPlus.Inset

/-! Properties of the directed edge tracing used by GDI+ RegionToPath. -/
namespace Kikizake.GdiPlus.InsetTrace

open Kikizake.GdiPlus.Inset

private def endpoint (pos dir : Cell) : Cell :=
  (pos.1 + dir.1, pos.2 + dir.2)

private def addReturn (start firstDir next : Cell) (edges : List Edge) : List Edge :=
  let marker := (start, firstDir)
  if next == start && !edges.contains marker then edges ++ [marker] else edges

/-- Unfold one visit using the available edges and a separate recursive call. -/
private def visit (start firstDir next dir : Cell) (available : List Edge) (corners : List Cell)
    (resume : Cell → Cell → List Edge → List Cell → Option (List Cell × List Edge)) :
    Option (List Cell × List Edge) := do
  let edge ← nextEdge available next dir
  let rest := available.erase edge
  let turns := if edge.2 != dir then next :: corners else corners
  if next == start && edge.2 == firstDir then pure (turns.reverse, rest)
  else resume next edge.2 rest turns


private theorem next_edge_matches_vertex (edges : List Edge) (pos dir : Cell) (edge : Edge)
    (chosen : nextEdge edges pos dir = some edge) : edge ∈ edges ∧ edge.1 = pos := by
  simp only [nextEdge] at chosen
  split at chosen
  · rename_i has
    simp only [Option.some.injEq] at chosen
    subst edge
    exact ⟨List.contains_iff_mem.mp has, rfl⟩
  · exact ⟨List.mem_of_find?_eq_some chosen, beq_iff_eq.mp (List.find?_some (p := fun e : Edge => e.1 == pos) chosen)⟩

private def remainingEdges (edges : List Edge) (marker : Edge) : Nat :=
  edges.length - edges.count marker

private theorem remaining_edges_append_marker (edges : List Edge) (marker : Edge) :
    remainingEdges (edges ++ [marker]) marker = remainingEdges edges marker := by
  simp [remainingEdges, List.count_append]

private theorem remaining_edges_decrease (edges : List Edge) (edge marker : Edge)
    (found : edge ∈ edges) (real : marker ≠ edge) :
    remainingEdges (edges.erase edge) marker < remainingEdges edges marker := by
  have bounded := List.count_le_length (a := marker) (l := edges.erase edge)
  rw [List.length_erase_of_mem found, List.count_erase_of_ne real] at bounded
  have nonempty : 0 < edges.length := by
    cases edges <;> simp_all
  simp only [remainingEdges, List.length_erase_of_mem found, List.count_erase_of_ne real]
  omega

/-- An extra visit can spend the synthetic return marker. All other visits
consume one real edge from the remaining list. -/
private theorem trace_loop_fuel_stable (start firstDir : Cell) (fuel extra : Nat) (pos dir : Cell)
    (edges : List Edge) (corners : List Cell) (enough : remainingEdges edges (start, firstDir) < fuel) :
    traceLoop start firstDir (fuel + extra) pos dir edges corners =
      traceLoop start firstDir fuel pos dir edges corners := by
  induction fuel generalizing pos dir edges corners with
  | zero => omega
  | succ n ih =>
    rw [show n + 1 + extra = n + extra + 1 by omega]
    let next := endpoint pos dir
    let marker := (start, firstDir)
    let available := addReturn start firstDir next edges
    change visit start firstDir next dir available corners (traceLoop start firstDir (n + extra)) =
      visit start firstDir next dir available corners (traceLoop start firstDir n)
    cases chosen : nextEdge available next dir with
    | none => simp [visit, chosen]
    | some edge =>
      have matched := next_edge_matches_vertex available next dir edge chosen
      by_cases closed : next = start ∧ edge.2 = firstDir
      · simp [visit, chosen]
        simp [closed]
      · simp [visit, chosen]
        simp [closed]
        have size : remainingEdges available marker = remainingEdges edges marker := by
          dsimp [available, addReturn]
          split
          · exact remaining_edges_append_marker edges marker
          · rfl
        have real : marker ≠ edge := by
          intro same
          have closing : next = start ∧ edge.2 = firstDir := by
            constructor
            · rw [← matched.2, ← same]
            · rw [← same]
          exact closed closing
        apply ih
        change remainingEdges (available.erase edge) marker < n
        have decrease := remaining_edges_decrease available edge marker matched.1 real
        change remainingEdges edges marker < n + 1 at enough
        omega


/-- The available edge count plus one suffices for a single walk. -/
theorem trace_loop_fuel_of_length (start firstDir : Cell) (fuel extra : Nat) (pos dir : Cell)
    (edges : List Edge) (corners : List Cell) (enough : edges.length < fuel) :
    traceLoop start firstDir (fuel + extra) pos dir edges corners =
      traceLoop start firstDir fuel pos dir edges corners := by
  apply trace_loop_fuel_stable
  unfold remainingEdges
  omega

private theorem trace_loop_remaining_length (start firstDir : Cell) (fuel : Nat) (pos dir : Cell)
    (edges : List Edge) (corners out : List Cell) (remain : List Edge)
    (found : traceLoop start firstDir fuel pos dir edges corners = some (out, remain)) :
    remain.length ≤ edges.length := by
  induction fuel generalizing pos dir edges corners with
  | zero => simp [traceLoop] at found
  | succ n ih =>
    let next := endpoint pos dir
    let marker := (start, firstDir)
    let available := addReturn start firstDir next edges
    change visit start firstDir next dir available corners (traceLoop start firstDir n) = some (out, remain) at found
    cases chosen : nextEdge available next dir with
    | none => simp [visit, chosen] at found
    | some edge =>
      have matched := next_edge_matches_vertex available next dir edge chosen
      have size : available.length ≤ edges.length + 1 := by
        dsimp [available, addReturn]
        split <;> simp
      have remaining : (available.erase edge).length ≤ edges.length := by
        rw [List.length_erase_of_mem matched.1]
        omega
      by_cases closed : next = start ∧ edge.2 = firstDir
      · simp [visit, chosen] at found
        simp [closed] at found
        simpa [← found.2] using remaining
      · simp [visit, chosen, closed] at found
        exact Nat.le_trans (ih _ _ _ _ found) remaining

private def chooseStart (earlier : Edge → Edge → Bool) (best : Option Edge) (edge : Edge) : Option Edge :=
  match best with
  | none => some edge
  | some current => if earlier edge current then some edge else best

private theorem found_in_start_fold (earlier : Edge → Edge → Bool) (edges : List Edge)
    (best : Option Edge) (chosen : Edge)
    (found : edges.foldl (chooseStart earlier) best = some chosen) : chosen ∈ edges ∨ best = some chosen := by
  induction edges generalizing best with
  | nil => exact Or.inr found
  | cons edge rest ih =>
    simp only [List.foldl_cons] at found
    rcases ih _ found with mem | chosenEq
    · exact Or.inl (List.mem_cons_of_mem _ mem)
    · cases best with
      | none =>
        simp [chooseStart] at chosenEq
        subst chosen
        simp
      | some retained =>
        by_cases replaces : earlier edge retained
        · simp [chooseStart, replaces] at chosenEq
          subst chosen
          simp
        · simp [chooseStart, replaces] at chosenEq
          exact Or.inr (congrArg some chosenEq)

private theorem original_start_edge_member (edges : List Edge) (edge : Edge)
    (found : startEdge edges = some edge) : edge ∈ edges := by
  let earlier (a b : Edge) := a.1.1 < b.1.1 || (a.1.1 == b.1.1 && a.1.2 < b.1.2)
  change edges.foldl (chooseStart earlier) none = some edge at found
  simpa using found_in_start_fold earlier edges none edge found

/-- Additional fuel cannot change extraction once there is a visit for each edge. -/
theorem loops_fuel_of_length (fuel extra : Nat) (edges : List Edge) (enough : edges.length ≤ fuel) :
    loops (fuel + extra) edges = loops fuel edges := by
  induction fuel generalizing edges with
  | zero =>
    have empty : edges = [] := List.length_eq_zero_iff.mp (by omega)
    subst edges
    cases extra <;> simp [loops, startEdge]
  | succ n ih =>
    rw [show n + 1 + extra = n + extra + 1 by omega]
    cases picked : startEdge edges with
    | none => simp [loops, picked]
    | some edge =>
      have present := original_start_edge_member edges edge picked
      have startRest : (edges.erase edge).length ≤ n := by
        rw [List.length_erase_of_mem present]
        omega
      cases walked : traceLoop edge.1 edge.2 (edges.length + 1) edge.1 edge.2 (edges.erase edge) [] with
      | none => simp [loops, picked, walked]
      | some pair =>
        obtain ⟨out, remain⟩ := pair
        have size := trace_loop_remaining_length edge.1 edge.2 (edges.length + 1) edge.1 edge.2 (edges.erase edge) [] out remain walked
        have fit := Nat.le_trans size startRest
        simp [loops, picked, walked, ih remain fit]



/-- The unit edges of a closed trace, together with the corners recorded when its
direction changes. A return to the start vertex alone does not close the walk. -/
inductive TraceWalk (start firstDir : Cell) : Edge → List Cell → List Edge → List Cell → Prop where
  | close (pos dir : Cell) (corners : List Cell)
      (arrived : (pos.1 + dir.1, pos.2 + dir.2) = start) :
      TraceWalk start firstDir (pos, dir) corners [(pos, dir)]
        (if firstDir != dir then start :: corners else corners).reverse
  | step (pos dir nextDir : Cell) (corners : List Cell) (walked : List Edge) (out : List Cell)
      {next : Cell}
      (arrived : (pos.1 + dir.1, pos.2 + dir.2) = next)
      (continues : ¬ (next = start ∧ nextDir = firstDir))
      (walk : TraceWalk start firstDir (next, nextDir)
        (if nextDir != dir then next :: corners else corners) walked out) :
      TraceWalk start firstDir (pos, dir) corners ((pos, dir) :: walked) out

private theorem trace_loop_walk_aux (start firstDir : Cell) (fuel : Nat) (pos dir : Cell)
    (edges : List Edge) (corners out : List Cell) (remain : List Edge)
    (oneMarker : edges.count (start, firstDir) ≤ 1)
    (found : traceLoop start firstDir fuel pos dir edges corners = some (out, remain)) :
    (start, firstDir) ∉ remain ∧ ∃ walked : List Edge,
      TraceWalk start firstDir (pos, dir) corners walked out ∧
      ((pos, dir) :: edges.filter (· != (start, firstDir))).Perm (walked ++ remain) := by
  induction fuel generalizing pos dir edges corners with
  | zero => simp [traceLoop] at found
  | succ n ih =>
    let next := endpoint pos dir
    let marker := (start, firstDir)
    let available := addReturn start firstDir next edges
    change visit start firstDir next dir available corners (traceLoop start firstDir n) = some (out, remain) at found
    have unchanged : available.filter (· != marker) = edges.filter (· != marker) := by
      dsimp [available, addReturn]
      split <;> simp [marker]
    have countAvailable : available.count marker ≤ 1 := by
      dsimp [available, addReturn]
      split
      · rename_i inserts
        have absent : marker ∉ edges := by
          simp only [Bool.and_eq_true] at inserts
          simpa using inserts.2
        have countZero : edges.count (start, firstDir) = 0 := List.count_eq_zero_of_not_mem absent
        simp [marker, List.count_append, countZero]
      · exact oneMarker
    cases chosen : nextEdge available next dir with
    | none => simp [visit, chosen] at found
    | some edge =>
      obtain ⟨present, atNext⟩ := next_edge_matches_vertex available next dir edge chosen
      have partition := (List.perm_cons_erase present).filter (· != marker)
      by_cases closed : next = start ∧ edge.2 = firstDir
      · simp [visit, chosen] at found
        simp [closed] at found
        have isMarker : edge = marker := Prod.ext (atNext.trans closed.1) closed.2
        have noMarker : marker ∉ remain := by
          rw [← found.2, isMarker, ← List.count_eq_zero]
          rw [List.count_erase_self]
          omega
        refine ⟨noMarker, [(pos, dir)], ?_, ?_⟩
        · rw [← found.1]
          simpa using TraceWalk.close (start := start) (firstDir := firstDir) pos dir corners closed.1
        · have keep : remain.filter (· != marker) = remain := by
            apply List.filter_eq_self.mpr
            intro e member
            have different : e ≠ marker := fun eq => noMarker (eq ▸ member)
            simp [different]
          rw [isMarker] at partition
          simp [unchanged] at partition
          have residual : available.erase marker = remain := isMarker ▸ found.2
          rw [residual, keep] at partition
          exact partition.cons _
      · simp [visit, chosen, closed] at found
        have notMarker : edge ≠ marker := fun eq =>
          closed ⟨atNext.symm.trans (congrArg Prod.fst eq), congrArg Prod.snd eq⟩
        have countRest : (available.erase edge).count marker ≤ 1 := by
          rw [List.count_erase_of_ne (Ne.symm notMarker)]
          exact countAvailable
        obtain ⟨noMarker, walked, walk, perm⟩ := ih _ _ _ _ countRest found
        refine ⟨noMarker, (pos, dir) :: walked, ?_, ?_⟩
        · exact .step pos dir edge.2 corners walked out (next := next) rfl closed (by simpa using walk)
        · have pickedReal : (edge != marker) = true := by simp [notMarker]
          simp only [List.filter_cons, pickedReal, ite_true, unchanged] at partition
          have isNext : edge = (next, edge.2) := Prod.ext atNext rfl
          have aligned : (edge :: (available.erase edge).filter (· != marker)).Perm (walked ++ remain) := by
            simpa only [← isNext] using perm
          exact (partition.trans aligned).cons _

/-- A successful trace partitions the input edges into the connected unit walk
that produced its corners and the edges left for the next contour. -/
theorem trace_loop_walk (start firstDir : Cell) (fuel : Nat) (pos dir : Cell)
    (edges : List Edge) (corners out : List Cell) (remain : List Edge)
    (noMarker : (start, firstDir) ∉ edges)
    (found : traceLoop start firstDir fuel pos dir edges corners = some (out, remain)) :
    ∃ walked : List Edge, TraceWalk start firstDir (pos, dir) corners walked out ∧
      ((pos, dir) :: edges).Perm (walked ++ remain) := by
  have count := List.count_eq_zero_of_not_mem noMarker
  have keep : edges.filter (· != (start, firstDir)) = edges := by
    apply List.filter_eq_self.mpr
    intro e member
    have different : e ≠ (start, firstDir) := fun eq => noMarker (eq ▸ member)
    simp [different]
  obtain ⟨_, walked, walk, perm⟩ := trace_loop_walk_aux start firstDir fuel pos dir edges corners out remain (by omega) found
  exact ⟨walked, walk, keep ▸ perm⟩


private theorem start_fold_none (earlier : Edge → Edge → Bool) (edges : List Edge)
    (best : Option Edge) (found : edges.foldl (chooseStart earlier) best = none) :
    edges = [] ∧ best = none := by
  induction edges generalizing best with
  | nil => exact ⟨rfl, found⟩
  | cons edge rest ih =>
    obtain ⟨_, impossible⟩ := ih _ found
    cases best <;> simp [chooseStart] at impossible
    split at impossible <;> contradiction

private theorem original_start_edge_none (edges : List Edge) (found : startEdge edges = none) :
    edges = [] := by
  let earlier (a b : Edge) := a.1.1 < b.1.1 || (a.1.1 == b.1.1 && a.1.2 < b.1.2)
  change edges.foldl (chooseStart earlier) none = none at found
  exact (start_fold_none earlier edges none found).1

/-- A contour's closed unit walk begins with its selected start edge and records
exactly the turns stored in the contour. -/
def ContourWalk (contour : List Cell) : List Edge → Prop
  | [] => False
  | first :: rest => TraceWalk first.1 first.2 first [] (first :: rest) contour

inductive ContourWalks : List (List Cell) → List (List Edge) → Prop where
  | nil : ContourWalks [] []
  | cons {contour : List Cell} {walk : List Edge}
      {contours : List (List Cell)} {walks : List (List Edge)} :
      ContourWalk contour walk → ContourWalks contours walks →
      ContourWalks (contour :: contours) (walk :: walks)

/-- For distinct input edges, successful contour extraction assigns every edge
to exactly one connected walk, preserving orientation and multiplicity. -/
theorem loops_partition_edges (fuel : Nat) (edges : List Edge) (contours : List (List Cell))
    (distinct : edges.Nodup) (found : loops fuel edges = some contours) :
    ∃ walks : List (List Edge), ContourWalks contours walks ∧ edges.Perm walks.flatten := by
  induction fuel generalizing edges contours with
  | zero =>
    cases edges with
    | nil =>
      simp [loops] at found
      subst contours
      exact ⟨[], .nil, .nil⟩
    | cons edge rest => simp [loops] at found
  | succ n ih =>
    cases picked : startEdge edges with
    | none =>
      simp [loops, picked] at found
      subst contours
      rw [original_start_edge_none edges picked]
      exact ⟨[], .nil, .nil⟩
    | some edge =>
      cases walked : traceLoop edge.1 edge.2 (edges.length + 1) edge.1 edge.2 (edges.erase edge) [] with
      | none => simp [loops, picked, walked] at found
      | some pair =>
        obtain ⟨out, remain⟩ := pair
        simp [loops, picked, walked] at found
        cases gathered : loops n remain with
        | none => simp [gathered] at found
        | some tail =>
          have emitted : out :: tail = contours := by simpa [gathered] using found
          subst contours
          have present := original_start_edge_member edges edge picked
          have noMarker : edge ∉ edges.erase edge := List.Nodup.not_mem_erase distinct
          obtain ⟨walk, turns, partition⟩ :=
            trace_loop_walk edge.1 edge.2 (edges.length + 1) edge.1 edge.2 (edges.erase edge) [] out remain
              noMarker walked
          have allEdges := (List.perm_cons_erase present).trans partition
          have remainingDistinct := (List.nodup_append.mp (allEdges.nodup_iff.mp distinct)).2.1
          obtain ⟨later, visits, remaining⟩ := ih remain tail remainingDistinct gathered
          have initial : ContourWalk out walk := by
            cases turns with
            | close => exact .close _ _ _ (by assumption)
            | step => exact .step _ _ _ _ _ _ (by assumption) (by assumption) (by assumption)
          exact ⟨walk :: later, .cons initial visits, allEdges.trans (remaining.append_left walk)⟩


private def edgeOwner (edge : Edge) : Cell :=
  let ((x, y), dir) := edge
  if dir = (0, 1) then (x, y)
  else if dir = (1, 0) then (x, y - 1)
  else if dir = (0, -1) then (x - 1, y - 1)
  else (x - 1, y)

private theorem boundary_nodup (cells : List Cell) (distinct : cells.Nodup) :
    (boundary cells).Nodup := by
  let walls (p : Cell) : List (Cell × Edge) :=
    let (x, y) := p
    [((x - 1, y), ((x, y), (0, 1))),
     ((x, y + 1), ((x, y + 1), (1, 0))),
     ((x + 1, y), ((x + 1, y + 1), (0, -1))),
     ((x, y - 1), ((x + 1, y), (-1, 0)))]
  let exposed (wall : Cell × Edge) : Option Edge :=
    if cells.contains wall.1 then none else some wall.2
  have owner (p : Cell) (e : Edge) (m : e ∈ (walls p).filterMap exposed) : edgeOwner e = p := by
    obtain ⟨source, wall, made⟩ := List.mem_filterMap.mp m
    have takesEdge : e = source.2 := by
      unfold exposed at made
      split at made <;> simp_all
    subst e
    rcases p with ⟨x, y⟩
    simp only [walls, List.mem_cons, List.not_mem_nil, or_false] at wall
    rcases wall with eq | eq | eq | eq <;> subst source <;> simp [edgeOwner]
  change List.Pairwise (· ≠ ·) (cells.flatMap fun p => (walls p).filterMap exposed)
  rw [List.pairwise_flatMap]
  constructor
  · intro p _
    rcases p with ⟨x, y⟩
    have different : ((walls (x, y)).map Prod.snd).Nodup := by
      simp [walls, List.nodup_cons]
    apply List.Pairwise.filterMap _ ?_ (List.pairwise_map.mp different)
    intro a b diff e he e' he'
    unfold exposed at he he'
    split at he <;> split at he' <;> simp_all
  · refine List.Pairwise.imp ?_ distinct
    intro p q different e ep f fq eq
    subst f
    exact different ((owner p e ep).symm.trans (owner q e fq))

/-- The actual intersection boundary has distinct edges, so successful tracing
decomposes it into the unit walks of the returned contours. -/
theorem intersection_boundary_walks (own whole : Mask) (contours : List (List Cell))
    (found : loops (boundary (intersection own whole)).length (boundary (intersection own whole)) = some contours) :
    ∃ walks : List (List Edge), ContourWalks contours walks ∧
      (boundary (intersection own whole)).Perm walks.flatten :=
  loops_partition_edges _ _ _ (boundary_nodup _ (intersection_nodup own whole)) found

open Kikizake in
def mirrors : List Mirror := [
  ⟨"gp.inset-trace", fun
    | [ax, ay, aw, ah, a, bx, by_, bw, bh, b] => do
      let own : Mask := ⟨(ax, ay), ← nat aw, ← nat ah, ← nat a⟩
      let whole : Mask := ⟨(bx, by_), ← nat bw, ← nat bh, ← nat b⟩
      let edges := boundary (intersection own whole)
      let figures ← loops edges.length edges
      pure (figures.flatMap fun pts => [Int.ofNat pts.length] ++ pts.flatMap fun (x, y) => [x, y])
    | _ => none⟩
]

end Kikizake.GdiPlus.InsetTrace
