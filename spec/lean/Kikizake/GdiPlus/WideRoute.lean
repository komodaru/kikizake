import Kikizake.GdiPlus.Dash
import Kikizake.GdiPlus.Wide
import Kikizake.GdiPlus.Anchor
import Kikizake.GdiPlus.Arc
import Kikizake.GdiPlus.Raster

/-! Compose the widening stages for centered pens with ordinary or built-in anchor
caps. The device matrix and its inverse, binary32 flattening, axes, dash walker,
joins, band outlines and anchor placement use the definitions from their own mirrors. -/
namespace Kikizake.GdiPlus.WideRoute

open Kikizake.Float
open Kikizake.GdiPlus.Flatten
open Kikizake.GdiPlus.Matrix
open Kikizake.GdiPlus.Wide

structure Pen where
  width : Nat
  miter : Nat
  join : Int
  startCap : Nat
  endCap : Nat
  compound : List Nat

structure DashStyle where
  style : Int
  cap : Int
  offset : Nat
  custom : List Nat

private structure Subpath where
  points : List Pair
  closed : Bool
  startCap : Nat
  endCap : Nat

private def pointEq (a b : Pair) : Bool :=
  let same x y := x == y || (isZero x && isZero y)
  same a.1 b.1 && same a.2 b.2

private def dedup (p : List Pair) : List Pair :=
  (p.foldl (fun out q =>
    let closeTo prev := flt (fabs (F32.sub q.1 prev.1)) 0x34000000 &&
      flt (fabs (F32.sub q.2 prev.2)) 0x34000000
    if out.head?.any closeTo then out else q :: out) []).reverse

private def penBands (r : Ops) (width halfWidth : Nat) : List Nat → List Pair
  | a :: b :: rest =>
    if a == b || (isZero a && isZero b) then penBands r width halfWidth rest
    else (r.sub halfWidth (r.mul a width), r.sub halfWidth (r.mul b width)) :: penBands r width halfWidth rest
  | _ => []

private def pointThrough (r : Ops) (m : List Nat) (p : Pair) : Pair :=
  apply r m p.1 p.2

private def toPt (r : Ops) (minv : List Nat) (p : Nat × Nat × Nat) : Pt :=
  let (x, y) := apply r minv p.1 p.2.1
  ⟨x, y, p.2.2 % 128, p.2.2 ≥ 128⟩

private def resultPoint (r : Ops) (m minv : List Nat) (thin : Bool) (o : Out) : Pt :=
  let p := if thin then pointThrough r minv o.point else o.point
  let (x, y) := pointThrough r m p
  ⟨x, y, o.type % 64, o.type ≥ 128⟩

def encodePoints (pts : List Pt) : List Int :=
  pts.flatMap fun p => [p.t + (if p.close then 128 else 0), F32.canon p.x, F32.canon p.y]

private def closedPoints (closed : Bool) (pts : List Pair) : List Pair :=
  if closed && pts.length > 2 &&
    (match pts.head?, pts.getLast? with
     | some first, some last => pointEq first last
     | _, _ => false)
  then pts.dropLast else pts

private def preparedPoints (r : Ops) (m : List Nat) (thin : Bool) (sub : Subpath) : Array Pair :=
  let points := if thin then sub.points.map (pointThrough r m) else sub.points
  (closedPoints sub.closed (dedup points)).toArray

/-- A closed figure attempts a join with two points. An open figure needs three,
and its unsupported join fails on x86 only. -/
def invalidJoinFails (x86 : Bool) (style : Int) (closed : Bool) (count : Nat) : Bool :=
  (style < 0 || style > 3) && count ≥ 2 && (closed || (x86 && count > 2))

theorem supported_join_never_fails (x86 closed : Bool) (style : Int) (count : Nat)
    (lo : 0 ≤ style) (hi : style ≤ 3) :
    invalidJoinFails x86 style closed count = false := by
  have hlo : ¬ style < 0 := by omega
  have hhi : ¬ style > 3 := by omega
  simp [invalidJoinFails, hlo, hhi]

theorem invalid_join_fails_at_first_join (x86 closed : Bool) (style : Int) (count : Nat)
    (invalid : style < 0 ∨ style > 3) :
    invalidJoinFails x86 style closed count = true ↔
      (closed = true ∧ count ≥ 2) ∨ (x86 = true ∧ count > 2) := by
  have bad : (decide (style < 0) || decide (style > 3)) = true := by
    simpa using invalid
  cases x86 <;> cases closed <;> simp [invalidJoinFails, bad] <;> omega

private def figureBands (d : Bool) (pen : Pen) (m : List Nat) (thin : Bool) (width : Nat)
    (doubleRound : Bool) (sub : Subpath) : Except Int (List (List Out)) := do
  let r := ops d
  let points := preparedPoints r m thin sub
  if points.size < 2 then return []
  if invalidJoinFails (!d) pen.join sub.closed points.size then throw (-2)
  let halfWidth := r.mul width half
  let whole : Band := ⟨width, halfWidth, r.sub halfWidth width, pen.miter, pen.join, false⟩
  let compound := pen.compound.length ≥ 4
  let bands := if pen.compound.isEmpty then [(whole.left, whole.right)] else penBands r width halfWidth pen.compound
  let apart cap := compound && (cap == 2 || cap == 3)
  let bandCap cap := if apart cap then 0 else cap
  let outlines := bands.flatMap fun (wl, wr) =>
    let b := { whole with left := wl, right := wr, compound := compound }
    if sub.closed then closedBand d b points
    else [openBand d b points (bandCap sub.startCap) (bandCap sub.endCap) doubleRound]
  if sub.closed then return outlines
  let extra := [(sub.startCap, true), (sub.endCap, false)].filterMap fun (cap, start) =>
    if apart cap then wholeCap d whole points cap start doubleRound else none
  return outlines ++ extra

/-- Flatten in device space and return the figure points to world space. -/
def flattenedWorld (d : Bool) (m minv : List Nat) (flatness : Nat) (path : List Pt) : Option (List Pt) := do
  let r := ops d
  let flat ← flatten r (some m) flatness path
  pure (flat.map (toPt r minv))

private def outlineSubpaths (d : Bool) (pen : Pen) (m minv : List Nat) (minor minimum : Nat)
    (doubleRound : Bool) (subs : List Subpath) : Except Int (List Pt) := do
  let r := ops d
  let thin := flt (r.mul pen.width minor) minimum
  let width := if thin then minimum else pen.width
  let outlines ← subs.mapM (figureBands d pen m thin width doubleRound)
  return outlines.flatten.flatMap fun fig => (closeFigure fig).map (resultPoint r m minv thin)

private def worldSubpaths (pen : Pen) (world : List Pt) : List Subpath :=
  (figures world).map fun f =>
    ⟨f.map (fun p => (p.x, p.y)), (f.getLast?.map (·.close)).getD false, pen.startCap, pen.endCap⟩

def centeredFromWorld (d : Bool) (pen : Pen) (m minv : List Nat) (world : List Pt) : Except Int (List Pt) :=
  outlineSubpaths d pen m minv (Stroke.axes d m).2 0x3f800008 false (worldSubpaths pen world)

def dashPattern (dash : DashStyle) : Option (List Nat) :=
  match dash.style with
  | 1 => some [0x40400000, one]
  | 2 => some [one, one]
  | 3 => some [0x40400000, one, one, one]
  | 4 => some [0x40400000, one, one, one, one, one]
  | 5 => if dash.custom.isEmpty then none else some dash.custom
  | _ => none

private def flatDashCap (dash : DashStyle) : Bool :=
  dash.cap != 2 && dash.cap != 3

private def dashedWith (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m minv : List Nat)
    (world : List Pt) (inset : Bool) : Option (Except Int (List Pt)) := do
  let some pattern := dashPattern dash | pure (centeredFromWorld d pen m minv world)
  let r := ops d
  let (major, minor) := Stroke.axes d m
  let cap := if flatDashCap dash then 0 else dash.cap.toNat
  let width := if inset then r.add pen.width pen.width else pen.width
  let unit := Dash.dashUnit r pen.width major (if inset then 0x40000000 else one)
  let (lengths, gap) := Dash.patternAtUnit r unit (cap != 0) pattern
  let lineOrDash line := if 17 ≤ line && line ≤ 20 then cap else line
  let spans ← (worldSubpaths pen world).mapM fun sub => do
    let points := sub.points.map (pointThrough r minv ∘ pointThrough r m)
    let off := r.sub (r.mul width dash.offset) (if sub.closed then gap else 0)
    Dash.walk fuel d sub.closed points.toArray lengths off pen.width cap
      (lineOrDash sub.startCap) (lineOrDash sub.endCap)
  let capStyle style := if inset && cap == 3 then 0 else style
  let subs := spans.flatten.map fun s => ⟨s.points.toList, false, capStyle s.startCap, capStyle s.endCap⟩
  let minimum := if inset then 0x40800000 else 0x3f800008
  pure (outlineSubpaths d { pen with width } m minv minor minimum inset subs)

def dashedFromWorld (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m minv : List Nat)
    (world : List Pt) : Option (Except Int (List Pt)) :=
  dashedWith fuel d pen dash m minv world false

/-- Closed inset dashes use a two-pixel dash unit minimum and a four-pixel outline minimum.
The outline and offset use the doubled pen width, and round caps split into two half-width arcs. -/
def insetDashFromWorld (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m minv : List Nat)
    (world : List Pt) : Option (Except Int (List Pt)) :=
  dashedWith fuel d pen dash m minv world true

def centeredPath (d : Bool) (pen : Pen) (m minv : List Nat) (flatness : Nat) (path : List Pt) :
    Option (Except Int (List Pt)) :=
  (flattenedWorld d m minv flatness path).map (centeredFromWorld d pen m minv)

def encodeOutline : Except Int (List Pt) → List Int
  | .error status => [status]
  | .ok pts => 0 :: encodePoints pts

/-- The point stream starts with 0 on success, -1 for a singular transform and
-2 when widening fails. -/
def centeredOutline (d : Bool) (pen : Pen) (m : List Nat) (flatness : Nat) (path : List Pt) :
    Option (List Int) := do
  match inverse (ops d) m with
  | none => pure [-1]
  | some minv => (centeredPath d pen m minv flatness path).map encodeOutline

private def capPoints (kind : Nat) (points : List Pair) : List Pt :=
  points.zipIdx.map fun ((x, y), i) =>
    ⟨x, y, if i == 0 then 0 else kind, i + 1 == points.length⟩

private def anchorReference (d : Bool) (cap : Nat) : Option (Nat × Nat × List Pt) :=
  let negative := neg F32.fmt
  let c := 0x3f3504f4
  let s := 0x3fddb3d7
  match cap with
  | 17 => some (c, 0, capPoints 1 [(negative c, negative c), (c, negative c), (c, c), (negative c, c)])
  | 18 => some (one, 0, capPoints 3 (Arc.ellipsePoints d (negative one) (negative one) 0x40000000 0x40000000))
  | 19 => some (one, 0, capPoints 1 [(0, one), (negative one, 0), (0, negative one), (one, 0)])
  | 20 => some (s, one, capPoints 1 [(0, 0), (negative one, negative s), (one, negative s)])
  | _ => none

/-- With no custom cap objects, only these four values start an anchor walk. -/
def noBuiltinAnchors (pen : Pen) : Bool :=
  let anchor cap := 17 ≤ cap && cap ≤ 20
  !anchor pen.startCap && !anchor pen.endCap

private def placeBuiltinAnchor (d : Bool) (cap : Nat) (point axis : Pair)
    (scale : Nat) (origin : Pair) : Pair :=
  let r := ops d
  let (x, y) := Anchor.place d point axis scale origin
  let signedZero := r.sub 0 0
  let keepY := cap == 18 && point.1 == neg F32.fmt one && isZero point.2 &&
    isZero axis.1 && flt axis.2 0 && origin.2 == 0
  (r.add x signedZero, if keepY then y else r.add y signedZero)

private def anchorEnd (d fromEnd : Bool) (cap : Nat) (origin : Pair) (width unit doubled : Nat)
    (points : List Anchor.Marked) : Option (List Anchor.Marked × List Pt) := do
  let some (length, inset, outline) := anchorReference d cap | pure (points, [])
  let reach := if flt unit width then width else unit
  let scale := if flt width doubled then doubled else width
  let (axis, kept) ← Anchor.trim d fromEnd points length inset reach
  let direction := (neg F32.fmt axis.1, neg F32.fmt axis.2)
  pure (kept, outline.map fun p =>
    let (x, y) := placeBuiltinAnchor d cap (p.x, p.y) direction scale origin
    { p with x, y })

private def anchorFigure (d : Bool) (pen : Pen) (unit doubled : Nat) (f : List Pt) :
    Option (List Pt × List Pt) := do
  if (f.getLast?.map (·.close)).getD false then pure (f, []) else
  let some first := f.head? | pure ([], [])
  let last := f.getLast?.getD first
  let points := f.map fun p => ((p.x, p.y), false)
  let (points, start) ← anchorEnd d false pen.startCap (first.x, first.y) pen.width unit doubled points
  let (points, finish) ← anchorEnd d true pen.endCap (last.x, last.y) pen.width unit doubled points
  let kept := (points.filter fun p => !p.2).map Prod.fst
  if kept.length == 1 then none else
    pure (kept.zipIdx.map (fun ((x, y), i) => ⟨x, y, if i == 0 then 0 else 1, false⟩), start ++ finish)

/-- Built-in anchors trim open figures before solid widening, then append the
anchor figures after all body figures. A single kept vertex fails before widening. -/
private def anchoredPath (dash : Option (Nat × DashStyle)) (d : Bool) (pen : Pen)
    (m : List Nat) (flatness : Nat) (path : List Pt) :
    Option (Except Int (List Pt)) := do
  let r := ops d
  match inverse r m with
  | none => pure (.error (-1))
  | some minv =>
    let world ← flattenedWorld d m minv flatness path
    let widenBody pts := match dash with
      | none => pure (centeredFromWorld d pen m minv pts)
      | some (fuel, style) => dashedFromWorld fuel d pen style m minv pts
    if noBuiltinAnchors pen then return ← widenBody world
    let (major, minor) := Stroke.axes d m
    let span := if flt major minor then major else minor
    let unit := r.div one span
    let doubled := r.div 0x40000000 span
    let some edited := (figures world).mapM (anchorFigure d pen unit doubled) | pure (.error (-2))
    let kept := edited.flatMap Prod.fst
    let body ← widenBody kept
    let anchors := edited.flatMap Prod.snd |>.map fun p =>
      let (x, y) := apply r m p.x p.y
      { p with x, y }
    pure (body.map (· ++ anchors))

private def anchoredWith (dash : Option (Nat × DashStyle)) (d : Bool) (pen : Pen)
    (m : List Nat) (flatness : Nat) (path : List Pt) : Option (List Int) :=
  (anchoredPath dash d pen m flatness path).map encodeOutline

def anchoredOutline (d : Bool) (pen : Pen) (m : List Nat) (flatness : Nat) (path : List Pt) :
    Option (List Int) := anchoredWith none d pen m flatness path

def anchoredDashedOutline (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle)
    (m : List Nat) (flatness : Nat) (path : List Pt) : Option (List Int) :=
  anchoredWith (some (fuel, dash)) d pen m flatness path

def dashedOutline (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (flatness : Nat) (path : List Pt) : Option (List Int) := do
  match inverse (ops d) m with
  | none => pure [-1]
  | some minv =>
    let world ← flattenedWorld d m minv flatness path
    let out ← dashedFromWorld fuel d pen dash m minv world
    pure (encodeOutline out)

theorem singular_matrix_leaves_no_outline (d : Bool) (pen : Pen) (m : List Nat)
    (flatness : Nat) (path : List Pt) (h : inverse (ops d) m = none) :
    centeredOutline d pen m flatness path = some [-1] := by
  simp [centeredOutline, h]

private def invalidJoinMatrix : List Nat := [one, 0, 0, one, 0, 0]

private def invalidJoinPen : Pen := ⟨0x40000000, 0x40800000, -1, 0, 0, []⟩

private def invalidJoinCorner : List Pt :=
  [⟨0, 0, 0, false⟩, ⟨0x40800000, 0, 1, false⟩, ⟨0x40800000, 0x40800000, 1, false⟩]

theorem invalid_join_rejects_closed_figures (d : Bool) :
    centeredOutline d invalidJoinPen invalidJoinMatrix 0x3e800000
      [⟨0, 0, 0, false⟩, ⟨0x40800000, 0, 1, true⟩] = some [-2] := by
  cases d <;> decide +kernel

theorem invalid_join_open_corner_depends_on_architecture :
    centeredOutline false invalidJoinPen invalidJoinMatrix 0x3e800000 invalidJoinCorner = some [-2] ∧
    (centeredOutline true invalidJoinPen invalidJoinMatrix 0x3e800000 invalidJoinCorner).bind List.head? = some 0 := by
  decide +kernel

theorem repeated_vertex_can_leave_no_open_join :
    (centeredOutline false invalidJoinPen invalidJoinMatrix 0x3e800000
      [⟨0, 0, 0, false⟩, ⟨0x40800000, 0, 1, false⟩, ⟨0x40800000, 0, 1, false⟩]).bind List.head? =
        some 0 := by
  decide +kernel

private def translation : List Nat := [one, 0, 0, one, 0x40400000, 0xc0000000]
private def linePath : List Pt := [⟨0, 0, 0, false⟩, ⟨0x40800000, 0, 1, false⟩]

theorem nearest_anchor_stores_positive_zero :
    placeBuiltinAnchor false 20 (0, 0) (0xbf800000, 0xbf800000) one
      (0x80000000, 0x80000000) = (0, 0) := by
  decide +kernel

theorem downward_anchor_stores_negative_zero :
    placeBuiltinAnchor true 18 (one, 0x80000000) (0xbf800000, 0) 0x40000000
      (0, 0) = (0x80000000, 0x40000000) := by
  decide +kernel

theorem vertical_round_anchor_preserves_positive_zero :
    placeBuiltinAnchor true 18 (0xbf800000, 0x80000000) (0, 0xbf800000) 0x40000000
      (0, 0) = (0x40000000, 0) := by
  decide +kernel

theorem singular_matrix_leaves_no_anchored_outline (d : Bool) (pen : Pen) (m : List Nat)
    (flatness : Nat) (path : List Pt) (h : inverse (ops d) m = none) :
    anchoredOutline d pen m flatness path = some [-1] := by
  simp [anchoredOutline, anchoredWith, anchoredPath, encodeOutline, h]

theorem anchor_dashes_without_pattern_use_solid_body (fuel : Nat) (d : Bool)
    (pen : Pen) (dash : DashStyle) (m : List Nat) (flatness : Nat) (path : List Pt)
    (h : dashPattern dash = none) :
    anchoredDashedOutline fuel d pen dash m flatness path = anchoredOutline d pen m flatness path := by
  simp [anchoredDashedOutline, anchoredOutline, anchoredWith, anchoredPath, dashedFromWorld, dashedWith, h]

theorem ordinary_caps_use_centered_outline (d : Bool) (pen : Pen) (m : List Nat)
    (flatness : Nat) (path : List Pt) (h : noBuiltinAnchors pen = true) :
    anchoredOutline d pen m flatness path = centeredOutline d pen m flatness path := by
  cases hi : inverse (ops d) m with
  | none => simp [anchoredOutline, anchoredWith, anchoredPath, centeredOutline, encodeOutline, hi]
  | some minv =>
    cases hw : flattenedWorld d m minv flatness path <;>
      simp [anchoredOutline, anchoredWith, anchoredPath, centeredOutline, centeredPath, hi, hw, h]

theorem ordinary_caps_use_dashed_outline (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle)
    (m : List Nat) (flatness : Nat) (path : List Pt) (h : noBuiltinAnchors pen = true) :
    anchoredDashedOutline fuel d pen dash m flatness path = dashedOutline fuel d pen dash m flatness path := by
  cases hi : inverse (ops d) m with
  | none => simp [anchoredDashedOutline, anchoredWith, anchoredPath, dashedOutline, encodeOutline, hi]
  | some minv =>
    cases hw : flattenedWorld d m minv flatness path with
    | none => simp [anchoredDashedOutline, anchoredWith, anchoredPath, dashedOutline, hi, hw, h]
    | some world =>
      cases hh : dashedFromWorld fuel d pen dash m minv world <;>
        simp [anchoredDashedOutline, anchoredWith, anchoredPath, dashedOutline, hi, hw, hh, h]

private theorem prepare_closed_anchor_figures (d : Bool) (pen : Pen) (unit doubled : Nat)
    (fs : List (List Pt)) (closed : ∀ f ∈ fs, (f.getLast?.map (·.close)).getD false = true) :
    fs.mapM (anchorFigure d pen unit doubled) = some (fs.map fun f => (f, [])) := by
  induction fs with
  | nil => rfl
  | cons f rest ih =>
    have hf := closed f (by simp)
    have hr : ∀ q ∈ rest, (q.getLast?.map (·.close)).getD false = true :=
      fun q hq => closed q (by simp [hq])
    simp [List.mapM_cons, anchorFigure, hf, ih hr]

theorem closed_paths_append_no_anchors (d : Bool) (pen : Pen) (m minv : List Nat)
    (flatness : Nat) (path world : List Pt) (hinv : inverse (ops d) m = some minv)
    (hworld : flattenedWorld d m minv flatness path = some world)
    (closed : ∀ f ∈ figures world, (f.getLast?.map (·.close)).getD false = true) :
    anchoredOutline d pen m flatness path =
      some (encodeOutline (centeredFromWorld d pen m minv (figures world).flatten)) := by
  have noAnchors (fs : List (List Pt)) : fs.flatMap (fun _ => ([] : List Pt)) = [] := by
    induction fs <;> simp_all
  by_cases h : noBuiltinAnchors pen = true
  · simp [anchoredOutline, anchoredWith, anchoredPath, hinv, hworld, h, figures_rejoin]
  · simp [anchoredOutline, anchoredWith, anchoredPath, hinv, hworld, h,
      prepare_closed_anchor_figures _ _ _ _ _ closed, List.flatMap_map, noAnchors, Except.map]
    cases centeredFromWorld d pen m minv (figures world).flatten <;> rfl

theorem diamond_anchor_follows_the_body :
    (anchoredOutline false ⟨0x40000000, 0x40800000, 0, 19, 0, []⟩
      translation 0x3e800000 linePath).map (·.drop 13) =
    some [0, 0x3f800000, 0xc0000000, 1, 0x40400000, 0xc0800000,
      1, 0x40a00000, 0xc0000000, 0x81, 0x40400000, 0] := by
  decide +kernel

private def overlapPath : List Pt :=
  [⟨0xbe800000, 0x40000000, 0, false⟩, ⟨0x3fe00000, 0x40900000, 1, false⟩,
    ⟨0x40c80000, 0x411c0000, 1, false⟩]

theorem overlapping_arrow_walks_leave_one_vertex :
    anchoredOutline false ⟨0x40980000, 0x41200000, 0, 20, 20, []⟩
      [one, 0, 0, one, 0, 0] 0x3e800000 overlapPath = some [-2] := by
  decide +kernel

theorem anchored_dash_keeps_round_cap :
    (anchoredDashedOutline 32 false ⟨0x40000000, 0x41200000, 0, 2, 17, []⟩
      ⟨1, 2, 0x3f000000, []⟩ [0xbf800000, 0, 0, one, 0x40400000, 0]
      0x3e800000 [⟨0, one, 0, false⟩, ⟨0x41000000, 0x40000000, 1, false⟩,
        ⟨0x41400000, 0x41100000, 1, false⟩]).map List.length = some 157 := by
  decide +kernel

theorem translated_solid_line :
    centeredOutline false ⟨0x40000000, 0x40800000, 0, 0, 0, []⟩ translation 0x3e800000 linePath =
    some [0, 0, 0x40400000, 0xc0400000, 1, 0x40e00000, 0xc0400000,
      1, 0x40e00000, 0xbf800000, 0x81, 0x40400000, 0xbf800000] := by
  decide +kernel

theorem thin_device_space_line :
    centeredOutline false ⟨0x3e800000, 0x40800000, 0, 0, 0, []⟩ translation 0x3e800000 linePath =
    some [0, 0, 0x40400000, 0xc0200002, 1, 0x40e00000, 0xc0200002,
      1, 0x40e00000, 0xbfbffffc, 0x81, 0x40400000, 0xbfbffffc] := by
  decide +kernel

theorem compound_caps_follow_bands :
    centeredOutline false ⟨0x40000000, 0x40800000, 0, 3, 3, [0, 0x3f000000, 0x3f400000, one]⟩
      translation 0x3e800000 linePath =
    some [0,
      0, 0x40400000, 0xc0400000, 1, 0x40e00000, 0xc0400000,
      1, 0x40e00000, 0xc0000000, 0x81, 0x40400000, 0xc0000000,
      0, 0x40400000, 0xbfc00000, 1, 0x40e00000, 0xbfc00000,
      1, 0x40e00000, 0xbf800000, 0x81, 0x40400000, 0xbf800000,
      0, 0x40400000, 0xbf800000, 1, 0x40000000, 0xc0000000, 0x81, 0x40400000, 0xc0400000,
      0, 0x40e00000, 0xc0400000, 1, 0x41000000, 0xc0000000, 0x81, 0x40e00000, 0xbf800000] := by
  decide +kernel

theorem no_pattern_matches_solid (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (flatness : Nat) (path : List Pt) (h : dashPattern dash = none) :
    dashedOutline fuel d pen dash m flatness path = centeredOutline d pen m flatness path := by
  cases hw : inverse (ops d) m with
  | none => simp [dashedOutline, centeredOutline, hw]
  | some minv =>
    cases hf : flattenedWorld d m minv flatness path <;>
      simp [dashedOutline, dashedFromWorld, dashedWith, centeredOutline, centeredPath, h, hw, hf]

private def dashedLine : List Pt := [⟨0, 0, 0, false⟩, ⟨0x40c00000, 0, 1, false⟩]

theorem dashed_line_widens_each_span :
    dashedOutline 16 false ⟨0x40000000, 0x40800000, 0, 0, 0, []⟩ ⟨2, 0, 0, []⟩
      translation 0x3e800000 dashedLine =
    some [0, 0, 0x40400000, 0xc0400000, 1, 0x40a00000, 0xc0400000,
      1, 0x40a00000, 0xbf800000, 0x81, 0x40400000, 0xbf800000,
      0, 0x40e00000, 0xc0400000, 1, 0x41100000, 0xc0400000,
      1, 0x41100000, 0xbf800000, 0x81, 0x40e00000, 0xbf800000] := by
  decide +kernel

theorem dashed_line_rounds_down :
    dashedOutline 16 true ⟨0x40000000, 0x40800000, 0, 0, 0, []⟩ ⟨2, 0, 0, []⟩
      translation 0x3e800000 dashedLine =
    some [0, 0, 0x40400000, 0xc0400000, 1, 0x409fffff, 0xc0400000,
      1, 0x409fffff, 0xbf800000, 0x81, 0x40400000, 0xbf800000,
      0, 0x40dfffff, 0xc0400001, 1, 0x41100000, 0xc0400001,
      1, 0x41100000, 0xbf7ffffe, 0x81, 0x40dfffff, 0xbf7ffffe] := by
  decide +kernel

/-- The widener has already applied the device transform. Stroke coverage uses
Winding with no additional pixel offset. -/
def rasterStrokeCoverage (d : Bool) (outline : Except Int (List Pt))
    (rows : Option Nat) (w h : Nat) : Option (List Int) := do
  match outline with
  | .error (-1) => pure (List.replicate (w * h) 0)
  | .error status => pure [status]
  | .ok outline =>
    let coverage ← Raster.fill (ops d) outline none true rows false w h
    pure (coverage.toList.map Int.ofNat)

def strokeCoverage (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle) (m : List Nat)
    (path : List Pt) (rows : Option Nat) (w h : Nat) : Option (List Int) := do
  rasterStrokeCoverage d (← anchoredPath (some (fuel, dash)) d pen m 0x3e800000 path) rows w h

theorem singular_wide_stroke_is_empty (fuel : Nat) (d : Bool) (pen : Pen) (dash : DashStyle)
    (m : List Nat) (path : List Pt) (rows : Option Nat) (w h : Nat)
    (hInv : inverse (ops d) m = none) :
    strokeCoverage fuel d pen dash m path rows w h = some (List.replicate (w * h) 0) := by
  simp [strokeCoverage, rasterStrokeCoverage, anchoredPath, hInv]

private def flatStrokePen : Pen := ⟨0x40000000, 0x40800000, 0, 0, 0, []⟩
private def solidStroke : DashStyle := ⟨0, 0, 0, []⟩
private def flatStrokeMatrix : List Nat := [one, 0, 0, one, 0, 0]
private def flatStrokePath : List Pt := [⟨one, 0x40000000, 0, false⟩, ⟨0x40a00000, 0x40000000, 1, false⟩]

/-- Two identical strokes have the same coverage as one because the outline is
filled with Winding. Alternate fill would cancel the duplicate contours. -/
theorem duplicate_wide_strokes_keep_coverage :
    strokeCoverage 16 false flatStrokePen solidStroke flatStrokeMatrix
      (flatStrokePath ++ flatStrokePath) none 6 4 =
    some [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0] ∧
    strokeCoverage 16 false flatStrokePen solidStroke flatStrokeMatrix flatStrokePath none 6 4 =
    strokeCoverage 16 false flatStrokePen solidStroke flatStrokeMatrix
      (flatStrokePath ++ flatStrokePath) none 6 4 ∧
    (do
      let .ok outline ← anchoredPath (some (16, solidStroke)) false flatStrokePen flatStrokeMatrix
        0x3e800000 (flatStrokePath ++ flatStrokePath) | none
      Raster.fill (ops false) outline none false none false 6 4) =
      some (Array.replicate 24 0) := by
  decide +kernel

/-- A figure consisting only of a start point contributes no band. The other
figure still draws when the pen has ordinary caps. -/
theorem ordinary_singleton_preserves_wide_stroke :
    let singleton : Pt := ⟨0, 0, 0, false⟩
    strokeCoverage 16 false flatStrokePen solidStroke flatStrokeMatrix
      (singleton :: flatStrokePath) none 6 4 =
    some [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0] := by
  decide +kernel

theorem shared_anchor_vertex_failure_has_no_coverage :
    strokeCoverage 16 false ⟨0x40980000, 0x41200000, 0, 20, 20, []⟩ solidStroke
      flatStrokeMatrix overlapPath none 8 8 = some [-2] := by
  decide +kernel

def points : List Int → Option (List Pt)
  | [] => some []
  | x :: y :: t :: rest => do
    let t ← nat t
    pure (⟨← nat x, ← nat y, t % 128, t ≥ 128⟩ :: (← points rest))
  | _ => none

def routeArgs : List Int → Option (Pen × List Nat × Nat × List Pt)
  | width :: miter :: join :: sc :: ec :: flatness :: a :: b :: c :: e :: x :: y :: count :: rest => do
    let n ← nat count
    let _ ← if n % 2 == 0 && n ≤ rest.length then some () else none
    let compound ← (rest.take n).mapM nat
    let pen : Pen := ⟨← nat width, ← nat miter, join, ← nat sc, ← nat ec, compound⟩
    pure (pen, ← [a, b, c, e, x, y].mapM nat, ← nat flatness, ← points (rest.drop n))
  | _ => none

def dashArgs : List Int → Option (DashStyle × List Int)
  | style :: cap :: offset :: count :: rest => do
    let n ← nat count
    let _ ← if n ≤ rest.length then some () else none
    pure (⟨style, cap, ← nat offset, ← (rest.take n).mapM nat⟩, rest.drop n)
  | _ => none

def mirrors : List Mirror := [
  ⟨"gp.wide-centered", fun
    | d :: rest => do
      let (pen, m, flatness, path) ← routeArgs rest
      centeredOutline (d != 0) pen m flatness path
    | _ => none⟩,
  ⟨"gp.wide-dashed", fun
    | d :: rest => do
      let (dash, rest) ← dashArgs rest
      let (pen, m, flatness, path) ← routeArgs rest
      dashedOutline 8192 (d != 0) pen dash m flatness path
    | _ => none⟩,
  ⟨"gp.wide-anchors", fun
    | d :: rest => do
      let (pen, m, flatness, path) ← routeArgs rest
      anchoredOutline (d != 0) pen m flatness path
    | _ => none⟩,
  ⟨"gp.wide-anchors-dashed", fun
    | d :: rest => do
      let (dash, rest) ← dashArgs rest
      let (pen, m, flatness, path) ← routeArgs rest
      anchoredDashedOutline 8192 (d != 0) pen dash m flatness path
    | _ => none⟩,
  ⟨"gp.wide-coverage", fun
    | rows :: w :: h :: _ :: d :: rest => do
      let (dash, rest) ← dashArgs rest
      let (pen, m, _, path) ← routeArgs rest
      let rows ← if rows = 0 then pure none else some <$> nat rows
      strokeCoverage 8192 (d != 0) pen dash m path rows (← nat w) (← nat h)
    | _ => none⟩
]

end Kikizake.GdiPlus.WideRoute
