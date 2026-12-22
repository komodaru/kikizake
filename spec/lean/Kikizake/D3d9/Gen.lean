import Kikizake.Mirror
import Kikizake.F32
import Kikizake.D3d9.Xyz
/-! Direct3D 9's generated texture coordinates (spec/d3d9draw.txt D3D9.STAGE.TCIGEN) and the
footprint of projected ones (STAGE.PROJFOOT), as src/model/d3d9draw.rs `camera_space`,
`camera_normal`, `tex_gen` (binary32, Kikizake.F32), `quad_origin` and `quad_duv` (binary64,
Kikizake.F64) compute them (mirrors `d3d9.camera`, `d3d9.normal`, `d3d9.texgen`, `d3d9.quad`,
`d3d9.quadduv`). -/
namespace Kikizake.D3d9.Gen

open Kikizake.F32 (add sub mul div)
open Kikizake.D3d9.Clip (zero half)
open Kikizake.D3d9.Line (one)
open Kikizake.D3d9.Xyz (mat xv two)

/-- D3D9.STAGE.TCIGEN: the camera-space position: the row (p, 1) times WORLD, then VIEW -/
def cameraSpace (p world view : List Nat) : List Nat := xv (xv [p.getD 0 0, p.getD 1 0, p.getD 2 0, one] world) view

/-- the determinant of the columns a, b, c, d, in f64: the 2 x 2 minors of a and b times those of
c and d -/
def volume (a b c d : List Nat) : Nat :=
  let m := fun (x y : List Nat) i j => F64.sub (F64.mul (x.getD i 0) (y.getD j 0)) (F64.mul (x.getD j 0) (y.getD i 0))
  let p := fun i j k l => F64.mul (m a b i j) (m c d k l)
  F64.add (F64.sub (F64.add (F64.add (F64.sub (p 0 1 2 3) (p 0 2 1 3)) (p 0 3 1 2)) (p 1 2 0 3)) (p 1 3 0 2)) (p 2 3 0 1)

/-- D3D9.STAGE.TCIGEN: (n, 0) through the inverse transpose of the whole 4 x 4 WORLD VIEW (the
product in f32, Cramer's rule in f64, each quotient rounded to f32), its first three, normalized in
f32 when asked -/
def cameraNormal (n a b : List Nat) (normalize : Bool) : List Nat :=
  let wv := mat a b
  let col := fun c => (List.range 4).map fun r => F64.ofF32 (wv.getD (r * 4 + c) 0)
  let normal := (List.range 4).map fun i => if i < 3 then F64.ofF32 (n.getD i 0) else 0
  let whole := volume (col 0) (col 1) (col 2) (col 3)
  let t := (List.range 3).map fun j =>
    let w := fun c => if c == j then normal else col c
    F64.toF32 (F64.div (volume (w 0) (w 1) (w 2) (w 3)) whole)
  if normalize then
    let l := F32.sqrt (add (add (mul (t.getD 0 0) (t.getD 0 0)) (mul (t.getD 1 0) (t.getD 1 0))) (mul (t.getD 2 0) (t.getD 2 0)))
    t.map fun x => div x l
  else t

/-- D3D9.STAGE.TCIGEN: the coordinates of mode g (0 passed through, 1 CAMERASPACENORMAL, 2
CAMERASPACEPOSITION, 3 CAMERASPACEREFLECTIONVECTOR, 4 SPHEREMAP) from camera-space c and normal nn,
as the row (g, 1): R = 2 (E.N) N - E, E = -P / |P| under LOCALVIEWER, else (0, 0, 1); SPHEREMAP
(Rx / m + 1/2, Ry / m + 1/2), m = 2 sqrt(Rx^2 + Ry^2 + (Rz - 1)^2) -/
def texGen (g : Nat) (c nn : List Nat) (local_ : Bool) : List Nat :=
  let c0 := c.getD 0 0
  let c1 := c.getD 1 0
  let c2 := c.getD 2 0
  let n0 := nn.getD 0 0
  let n1 := nn.getD 1 0
  let n2 := nn.getD 2 0
  let pl := F32.sqrt (add (add (mul c0 c0) (mul c1 c1)) (mul c2 c2))
  let neg := Float.neg F32.fmt
  let (e0, e1, e2) := if local_ then (div (neg c0) pl, div (neg c1) pl, div (neg c2) pl) else (zero, zero, one)
  let en := add (add (mul e0 n0) (mul e1 n1)) (mul e2 n2)
  let r0 := sub (mul (mul two en) n0) e0
  let r1 := sub (mul (mul two en) n1) e1
  let r2 := sub (mul (mul two en) n2) e2
  let gs : List Nat := match g with
    | 0 => [zero, zero, zero]
    | 1 => [n0, n1, n2]
    | 2 => [c0, c1, c2]
    | 3 => [r0, r1, r2]
    | _ =>
      let m := mul two (F32.sqrt (add (add (mul r0 r0) (mul r1 r1)) (mul (sub r2 one) (sub r2 one))))
      [add (div r0 m) half, add (div r1 m) half, zero]
  gs ++ [one]

/-- D3D9.STAGE.TCIGEN: CAMERASPACENORMAL is the normal, CAMERASPACEPOSITION the position -/
theorem normal_position (c nn : List Nat) (l : Bool) :
    texGen 1 c nn l = [nn.getD 0 0, nn.getD 1 0, nn.getD 2 0, one] ∧ texGen 2 c nn l = [c.getD 0 0, c.getD 1 0, c.getD 2 0, one] := by
  simp [texGen]

/-- D3D9.STAGE.TCIGEN: the position is through WORLD first, then VIEW -/
theorem world_then_view (p world view : List Nat) :
    cameraSpace p world view = xv (xv [p.getD 0 0, p.getD 1 0, p.getD 2 0, one] world) view := rfl

/-- D3D9.STAGE.TCIGEN: without LOCALVIEWER the reflection is about E = (0, 0, 1) -/
theorem reflect_infinite (c nn : List Nat) :
    texGen 3 c nn false = [sub (mul (mul two (add (add (mul zero (nn.getD 0 0)) (mul zero (nn.getD 1 0))) (mul one (nn.getD 2 0)))) (nn.getD 0 0)) zero,
      sub (mul (mul two (add (add (mul zero (nn.getD 0 0)) (mul zero (nn.getD 1 0))) (mul one (nn.getD 2 0)))) (nn.getD 1 0)) zero,
      sub (mul (mul two (add (add (mul zero (nn.getD 0 0)) (mul zero (nn.getD 1 0))) (mul one (nn.getD 2 0)))) (nn.getD 2 0)) one, one] := by
  simp [texGen]

/-- D3D9.STAGE.PROJFOOT: the offset from pixel (px, py) to its 2 x 2 quad's top-left pixel -/
def quadOrigin (px py : Int) : Int × Int := (if px % 2 = 0 then 0 else -1, if py % 2 = 0 then 0 else -1)

/-- D3D9.STAGE.PROJFOOT: all four pixels of a quad take their footprint from one pixel -/
theorem quad_shared (px py : Int) :
    let o := quadOrigin px py
    px + o.1 = 2 * (px / 2) ∧ py + o.2 = 2 * (py / 2) := by
  simp only [quadOrigin]
  constructor <;> split <;> omega

/-- the sets' (s/q, t/q) of an attribute vector: sets at 9, 12, 14, their q at 16, 17, 18 (f64) -/
def stOf (at' : List Nat) : List (Nat × Nat) :=
  [(9, 16), (12, 17), (14, 18)].map fun (u, q) => (F64.div (at'.getD u 0) (at'.getD q 0), F64.div (at'.getD (u + 1) 0) (at'.getD q 0))

/-- D3D9.STAGE.PROJFOOT: each set's footprint: the top-left pixel's (s/q, t/q) against its right
(r) and lower (d) neighbours', ((ds/dx, ds/dy), (dt/dx, dt/dy)) -/
def quadDuv (c r d : List Nat) : List ((Nat × Nat) × (Nat × Nat)) :=
  ((stOf c).zip ((stOf r).zip (stOf d))).map fun (c, r, d) => ((F64.sub r.1 c.1, F64.sub d.1 c.1), (F64.sub r.2 c.2, F64.sub d.2 c.2))

/-- D3D9.STAGE.PROJFOOT: the footprint is of the projected coordinates s/q, t/q -/
theorem projected (c r d : List Nat) (i : Nat) :
    (quadDuv c r d)[i]? = (((stOf c).zip ((stOf r).zip (stOf d)))[i]?).map fun (c, r, d) =>
      ((F64.sub r.1 c.1, F64.sub d.1 c.1), (F64.sub r.2 c.2, F64.sub d.2 c.2)) := by
  simp [quadDuv]

theorem three_sets (c r d : List Nat) : (quadDuv c r d).length = 3 := by simp [quadDuv, stOf]

private def mat16 (ws : List Nat) (k : Nat) : List Nat := (ws.drop (16 * k)).take 16

def mirrors : List Mirror := [
  ⟨"d3d9.camera", fun
    | px :: py :: pz :: ms => do
      let m ← ms.mapM nat
      if m.length != 32 then none
      pure ((cameraSpace [← nat px, ← nat py, ← nat pz] (mat16 m 0) (mat16 m 1)).map fun b => (F32.canon b : Int))
    | _ => none⟩,
  ⟨"d3d9.normal", fun
    | nm :: n0 :: n1 :: n2 :: ms => do
      let m ← ms.mapM nat
      if m.length != 32 then none
      pure ((cameraNormal [← nat n0, ← nat n1, ← nat n2] (mat16 m 0) (mat16 m 1) (nm != 0)).map fun b => (F32.canon b : Int))
    | _ => none⟩,
  ⟨"d3d9.texgen", fun
    | [g, l, c0, c1, c2, c3, n0, n1, n2] => do
      pure ((texGen (← nat g) [← nat c0, ← nat c1, ← nat c2, ← nat c3] [← nat n0, ← nat n1, ← nat n2] (l != 0)).map fun b => (F32.canon b : Int))
    | _ => none⟩,
  ⟨"d3d9.quad", fun
    | [px, py] => do let o := quadOrigin px py; pure [o.1, o.2]
    | _ => none⟩,
  ⟨"d3d9.quadduv", fun
    | ws => do
      let ns ← ws.mapM nat
      if ns.length != 114 then none
      let rec joins : List Nat → List Nat
        | h :: l :: r => F64.join h l :: joins r
        | _ => []
      let vs := joins ns
      let out := quadDuv (vs.take 19) ((vs.drop 19).take 19) (vs.drop 38)
      pure (out.flatMap fun ((a, b), (c, d)) => [a, b, c, d].flatMap fun x => F64.halves (F64.canon x))⟩
]

end Kikizake.D3d9.Gen
