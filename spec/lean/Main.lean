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

def main : IO Unit := do
  loop (← IO.getStdin) (← IO.getStdout) none
