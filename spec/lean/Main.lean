import Kikizake
/-! `mirror`: reads calls (a mirrored definition's name and its integer arguments, one per line)
from standard input and prints each one's answer on a line of its own (`kikizake lean`). -/
open Kikizake

def mirrors : List Mirror :=
  Gdi.Blend.mirrors ++ Gdi.Stretch.mirrors ++ Gdi.Xform.mirrors ++ Gdi.Gradient.mirrors ++
  OpenGL.Evaluator.mirrors ++ Gdi.Hfd.mirrors ++
  Gdi.Glyph.mirrors ++
  Gdi.Arc.mirrors ++
  GdiPlus.Conv.mirrors ++ D3d12.Footprint.mirrors ++ D3d12.Alloc.mirrors ++ D3d12.Create.mirrors ++ D3d12.Copyable.mirrors ++ Dxgi.Args.mirrors ++ Dxgi.SmallFloat.mirrors ++ Dxgi.Srgb.mirrors ++
  D3d7.RampSlope.mirrors ++
  D3d9.Pixel.mirrors ++ D3d9.Raster.mirrors ++ D3d9.Fvf.mirrors ++ D3d9.Stage.mirrors ++ D3d9.Fog.mirrors ++ D3d9.Arg.mirrors ++ D3d9.Formats.mirrors ++ D3d9.Decl.mirrors ++ D3d9.Shade.mirrors ++ D3d9.Clip.mirrors ++ D3d9.Draw.mirrors ++ D3d9.Line.mirrors ++ D3d9.Xyz.mirrors ++ D3d9.Aniso.mirrors ++ D3d9.Gen.mirrors ++
  F32.mirrors ++
  D3d9.Tex.mirrors ++ D3d9.Texel.mirrors ++ D3d9.Chain.mirrors ++ D3d9.Blend.mirrors ++ D3d9.Filter.mirrors ++ D3d9.Coord.mirrors ++
  GdiPlus.Blend.mirrors ++
  GdiPlus.Matrix.mirrors ++
  GdiPlus.Flatten.mirrors ++
  GdiPlus.Dither.mirrors ++
  GdiPlus.Linear.mirrors ++
  GdiPlus.Recolor.mirrors ++
  GdiPlus.Stroke.mirrors ++
  GdiPlus.Arc.mirrors ++
  GdiPlus.Raster.mirrors ++
  GdiPlus.Line.mirrors ++
  GdiPlus.Chain.mirrors ++
  GdiPlus.Dash.mirrors ++
  GdiPlus.Inset.mirrors ++
  GdiPlus.Wide.mirrors ++ GdiPlus.Anchor.mirrors ++
  GdiPlus.WideRoute.mirrors ++
  GdiPlus.InsetRoute.mirrors ++
  GdiPlus.InsetTrace.mirrors ++
  D3d11.Raster.mirrors ++ D3d11.Draw.mirrors ++ D3d11.Texture.mirrors ++
  D3d11.Desc.mirrors ++
  D3d11.View.mirrors ++
  D3d11.Filter.mirrors ++
  D3d11.Merge.mirrors ++
  D3d11.Interp.mirrors ++
  D3d11.Clip.mirrors ++
  D3d11.Line.mirrors ++
  D3d11.Layout.mirrors ++
  D3d11.Lod.mirrors ++
  D3d11.Copy.mirrors ++ D3d11.ResolveMean.mirrors ++
  DWrite.Advance.mirrors ++
  DWrite.Metrics.mirrors ++
  D3dx9.DxtEnc.mirrors

-- Requests from the Rust runner are contiguous by mirror; the last resolved
-- definition is a cache hint only. A different name still uses the same lookup.
def answerCached (last : Option Mirror) (line : String) : Option Mirror × String :=
  match ((line.replace "\n" "").replace "\r" "").splitOn " " with
  | name :: args =>
    let found := match last with
      | some m => if m.name == name then some m else mirrors.find? (·.name == name)
      | none => mirrors.find? (·.name == name)
    let result := match found, args.mapM String.toInt? with
      | some m, some xs => match m.run xs with
        | some r => " ".intercalate (r.map toString)
        | none => "outside"
      | none, _ => "unknown " ++ name
      | _, none => "malformed"
    (found, result)
  | [] => (none, "malformed")

def answer (line : String) : String := (answerCached none line).2

-- Changing the cached name must not change an answer, including rejected input.
def cacheMatches (last : Option Mirror) (lines : List String) : Bool :=
  match lines with
  | [] => true
  | line :: rest =>
    let (next, got) := answerCached last line
    got == answer line && cacheMatches next rest

#guard cacheMatches none [
  "gl.control_index 0 0 0 0 0\n", "gl.control_index 2 3 4 5 6\r\n",
  "gl.control_index -1 0 0 0 0", "gl.control_index bad",
  "d3d12.small_tiles bad", "missing 1", "missing bad",
  "gl.control_index 1 2 3 4 5", "", "gl.control_index 0 0 0 0 0"
]

partial def loop (i : IO.FS.Stream) (o : IO.FS.Stream) (last : Option Mirror) : IO Unit := do
  let line ← i.getLine
  if line.isEmpty then return
  let (next, result) := answerCached last line
  o.putStrLn result
  loop i o next


-- A bounded batch contains one name, a common arity,
-- and a sequence of signed little-endian 64-bit argument tuples.
partial def readExact (i : IO.FS.Stream) (n : Nat) (acc : ByteArray := ByteArray.empty) : IO ByteArray := do
  if acc.size == n then return acc
  let bytes ← i.read (n - acc.size).toUSize
  if bytes.isEmpty then throw (IO.userError "truncated batch")
  readExact i n (acc ++ bytes)

def le (b : ByteArray) (offset width : Nat) : UInt64 := Id.run do
  let mut value : UInt64 := 0
  for j in [:width] do
    value := value ||| (b.get! (offset+j)).toUInt64 <<< (j*8).toUInt64
  return value

def putLe (b : ByteArray) (v : UInt64) (width : Nat) : ByteArray := Id.run do
  let mut out := b
  for j in [:width] do
    out := out.push ((v >>> (j*8).toUInt64).toUInt8)
  return out

partial def binaryLoop (i o : IO.FS.Stream) : IO Unit := do
  let first ← i.read 8
  if first.isEmpty then return
  let header ← readExact i 8 first
  let nameLen := (le header 0 2).toNat
  let arity := (le header 2 2).toNat
  let count := (le header 4 4).toNat
  let payloadSize := nameLen + arity * count * 8
  if nameLen == 0 || count == 0 || count > 4096 || payloadSize > 1048576 then
    throw (IO.userError "invalid batch size")
  let data ← readExact i payloadSize
  let some name := String.fromUTF8? (data.extract 0 nameLen) | throw (IO.userError "invalid mirror name")
  let some mirror := mirrors.find? (·.name == name) | throw (IO.userError "unknown mirror")
  let mut out := ByteArray.emptyWithCapacity (count * 10)
  for row in [:count] do
    let mut args : List Int := []
    for j in [:arity] do
      let off := nameLen + (row * arity + arity - 1 - j) * 8
      args := (le data off 8).toInt64.toInt :: args
    match mirror.run args with
    | none => out := putLe out 65535 2
    | some xs =>
      if xs.length >= 65535 then throw (IO.userError "too many answers")
      out := putLe out xs.length.toUInt64 2
      for x in xs do
        let v := Int64.ofInt x
        if v.toInt != x then throw (IO.userError "answer outside signed 64-bit range")
        out := putLe out v.toUInt64 8
  o.write out
  binaryLoop i o

def main (args : List String) : IO Unit := do
  let i ← IO.getStdin
  let o ← IO.getStdout
  if args == ["--binary"] then
    binaryLoop i o
  else if args.isEmpty then
    loop i o none
  else
    throw (IO.userError "unexpected arguments")

