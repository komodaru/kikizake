//! The model of runner/gdipath.c's ops (spec/gdipath.txt): the path bracket, GetPath, paths of
//! lines, rectangles, ellipses and Béziers, FlattenPath, StrokePath, FillPath & co.
//!
//! Sources (Microsoft Learn): "BeginPath", "EndPath", "AbortPath", "CloseFigure", "GetPath",
//! "FlattenPath", "WidenPath", "StrokePath", "FillPath", "StrokeAndFillPath", "PathToRegion",
//! "SelectClipPath", "SetMiterLimit", "Paths" (which functions a path records).

use crate::spec::{clause, open};
use super::gdiline::Fix28;
use super::gdi::{Gdi, Slot};
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::hit;

/// a coordinate in 28.4 fixed point, as GDI keeps a path's points
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix(pub i32);

impl Fix {
    pub fn int(v: i32) -> Fix {
        Fix(v.saturating_mul(16))
    }
    /// GetPath's integer: the nearest, halves up (MEASURED, GDI.PATH.CURVEPOINTS), past
    /// 32 bits for a point within 8 of 2^31 (path ellipsewrap-19: 2^27)
    pub fn round(self) -> i32 {
        // ((x + 8) >> 4 lies in -2^27 ..= 2^27 for every 32-bit x)
        i32::try_from(i64::from(self.0).saturating_add(8) >> 4).unwrap_or(i32::MAX)
    }
    /// the integer below: the logical current position after AngleArc (MEASURED, golden path
    /// anglearc-*)
    pub fn floor(self) -> i32 {
        self.0 >> 4
    }
    /// the integer it is, when it is one
    pub fn exact(self) -> Option<i32> {
        (self.0 & 15 == 0).then_some(self.0 >> 4)
    }
}

/// what a path point is (GetPath's PT_MOVETO 6, PT_LINETO 2, PT_BEZIERTO 4)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Move,
    Line,
    Bezier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pt {
    pub x: Fix,
    pub y: Fix,
    pub kind: Kind,
    /// PT_CLOSEFIGURE
    pub close: bool,
}

impl Pt {
    fn int(at: (i32, i32), kind: Kind) -> Pt {
        Pt { x: Fix::int(at.0), y: Fix::int(at.1), kind, close: false }
    }
    fn fix(at: (i32, i32), kind: Kind) -> Pt {
        Pt { x: Fix(at.0), y: Fix(at.1), kind, close: false }
    }
    /// GetPath's type byte
    fn ty(&self) -> u8 {
        let t = match self.kind {
            Kind::Move => 6,
            Kind::Line => 2,
            Kind::Bezier => 4,
        };
        t | u8::from(self.close)
    }
    fn at(&self) -> (i32, i32) {
        (self.x.0, self.y.0)
    }
}

/// a DC's path: none, open (being recorded) or closed (EndPath done)
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Path {
    #[default]
    None,
    Open(Vec<Pt>),
    Closed(Vec<Pt>),
}

fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}

/// AngleArc's x, y, radius (a DWORD), start and sweep (float, as strtod reads them)
pub fn angle_args(op: &Op) -> Res<(i32, i32, u32, f32, f32)> {
    let [_, _, x, y, r, a, b] = &op.tok[..] else { return Err(Fail::Bad) };
    let int = |t: &String| num(t).and_then(|v| i32::try_from(v).ok()).ok_or(Fail::Bad);
    let float = |t: &String| t.parse::<f64>().map(|v| v as f32).map_err(|_| Fail::Bad);
    Ok((int(x)?, int(y)?, int(r)? as u32, float(a)?, float(b)?))
}

/// a line op of gdiline.c while a path is open: its points go into the path, nothing is drawn
pub fn record(sl: &mut Slot, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let Path::Open(p) = &mut sl.ext.path else { return Ok(false) };
    let t0 = op.tok[0].as_str();
    if t0 == "anglearc" {
        let (x, y, r, st, sw) = angle_args(op)?;
        if i32::try_from(r).is_err() {
            // (the radius read signed: zero or negative fails — golden path anglearc-neg)
            hit(clause::GDI_PATH_RECORD);
            hit(clause::GDI_PATH_ANGLEARC);
            out.push("ret 0".into());
            return Ok(true);
        }
        let Some(arc) = super::gdiarc::angle_arc(x, y, r, st, sw) else {
            // (coordinates out of GDI's range: not measured)
            return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
        };
        hit(clause::GDI_PATH_RECORD);
        hit(clause::GDI_PATH_ANGLEARC);
        if p.last().is_none_or(|l| l.close) {
            p.push(Pt::int(sl.ext.pos, Kind::Move));
        }
        p.push(Pt::fix(arc.start, Kind::Line));
        for g in &arc.beziers {
            for q in g {
                p.push(Pt::fix(*q, Kind::Bezier));
            }
        }
        let last = p.last().ok_or(Fail::Bad)?;
        sl.ext.pos = (last.x.floor(), last.y.floor());
        out.push("ret 1".into());
        return Ok(true);
    }
    let pts: Vec<(i32, i32)> = op.tok[2.min(op.tok.len())..].chunks(2).map(|c| Ok((num(&c[0]).ok_or(Fail::Bad)? as i32, num(c.get(1).ok_or(Fail::Bad)?).ok_or(Fail::Bad)? as i32))).collect::<Res<_>>()?;
    hit(clause::GDI_PATH_RECORD);
    // (a figure starts at the current position when the path has no open figure there)
    let start = |p: &mut Vec<Pt>, pos: (i32, i32)| {
        if p.last().is_none_or(|l| l.close) {
            p.push(Pt::int(pos, Kind::Move));
        }
    };
    let close = |p: &mut Vec<Pt>| {
        if let Some(l) = p.last_mut() {
            l.close = true;
        }
    };
    match t0 {
        "moveto" => {
            let old = sl.ext.pos;
            sl.ext.pos = pts[0];
            sl.ext.dash = 0;
            out.push(format!("pos {} {}", old.0, old.1));
            return record_move(p, sl.ext.pos);
        }
        "lineto" | "polylineto" => {
            // A Polyline leaves an open line but keeps the DC position. LineTo
            // continues it only when the endpoint is at that position (#656).
            let at = Pt::int(sl.ext.pos, Kind::Move);
            if p.last().is_none_or(|l| l.close || (t0 == "lineto" && l.kind == Kind::Line && l.at() != at.at())) {
                p.push(at);
            }
            for &q in &pts {
                p.push(Pt::int(q, Kind::Line));
            }
            sl.ext.pos = *pts.last().ok_or(Fail::Bad)?;
            out.push("ret 1".into());
        }
        "polyline" | "polygon" => {
            hit(clause::GDI_PATH_POLYSHORT);
            if pts.len() < 2 {
                out.push("ret 0".into());
                return Ok(true);
            }
            if p.last().is_some_and(|l| l.kind == Kind::Move) {
                p.pop();
            }
            p.push(Pt::int(pts[0], Kind::Move));
            for &q in &pts[1..] {
                p.push(Pt::int(q, Kind::Line));
            }
            if t0 == "polygon" {
                close(p);
            }
            out.push("ret 1".into());
        }
        "polybezier" | "polybezierto" => {
            let to = t0 == "polybezierto";
            let n = if to { pts.len() } else { pts.len().saturating_sub(1) };
            if pts.is_empty() || n % 3 != 0 {
                return Err(Fail::Bad);
            }
            // MEASURED: PolyBezier begins a figure at its first point (replacing a lone
            // MoveToEx), PolyBezierTo continues from the current position; the points are kept
            // as given, PT_BEZIERTO each
            hit(clause::GDI_PATH_BEZIER);
            if to {
                start(p, sl.ext.pos);
            } else {
                record_move(p, pts[0])?;
            }
            for &q in &pts[pts.len() - n..] {
                p.push(Pt::int(q, Kind::Bezier));
            }
            if to {
                sl.ext.pos = *pts.last().ok_or(Fail::Bad)?;
            }
            out.push("ret 1".into());
        }
        "rectangle" | "ellipse" | "roundrect" | "arc" | "arcto" | "pie" | "chord"
            if matches!(pts.as_slice(), [a, b, ..] if a.0 == b.0 || a.1 == b.1) => {
            let expected = match t0 { "rectangle" | "ellipse" => 2, "roundrect" => 3, _ => 4 };
            if pts.len() != expected { return Err(Fail::Bad); }
            // Both arc directions and reversed endpoints leave even an open figure intact.
            hit(clause::GDI_PATH_EMPTYBOX);
            out.push("ret 1".into());
        }
        "rectangle" | "roundrect" if t0 == "rectangle" || (pts.len() == 3 && (pts[2].0 == 0 || pts[2].1 == 0)) => {
            // (RoundRect with a corner 0 wide or high is Rectangle: MEASURED, arcpath-25/48/90)
            hit(if t0 == "rectangle" { clause::GDI_PATH_RECT } else { clause::GDI_PATH_ROUNDFLAT });
            let [a, b, ..] = pts[..] else { return Err(Fail::Bad) };
            // (GM_COMPATIBLE: the right and bottom edges excluded)
            let (l, r) = (a.0.min(b.0), a.0.max(b.0).wrapping_sub(1));
            let (t, b) = (a.1.min(b.1), a.1.max(b.1).wrapping_sub(1));
            let c = if sl.ext.arcdir == 2 { [(r, b), (l, b), (l, t), (r, t)] } else { [(r, t), (l, t), (l, b), (r, b)] };
            for (i, q) in c.iter().enumerate() {
                p.push(Pt::int(*q, if i == 0 { Kind::Move } else { Kind::Line }));
            }
            close(p);
            out.push("ret 1".into());
        }
        "ellipse" => {
            let [mut a, mut b] = pts[..] else { return Err(Fail::Bad) };
            if sl.ext.map.path_sixteenths() {
                hit(clause::GDI_PATH_ELLIPSEMAP);
                a = (sixteenths_to_pixel(a.0), sixteenths_to_pixel(a.1));
                b = (sixteenths_to_pixel(b.0), sixteenths_to_pixel(b.1));
            }
            let (l, r) = (a.0.min(b.0), a.0.max(b.0));
            let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
            // MEASURED: four Béziers in 28.4 around (l, t) - (r - 1, b - 1), from the right
            // end of the middle row, counterclockwise (upwards) or, with AD_CLOCKWISE,
            // clockwise; each control point the radius times 1 - 4/3 (sqrt 2 - 1) in from the
            // box's edge, that inset rounded down across, and down the box rounded up
            // counterclockwise, down clockwise
            hit(clause::GDI_PATH_ELLIPSE);
            // (a box whose 32-bit 28.4 width is 0 or -2^31 records nothing, the call succeeds)
            if let Some(c) = ellipse_points(l, t, r, bt, sl.ext.arcdir == 2) {
                p.push(Pt::fix(c[0], Kind::Move));
                for q in &c[1..] {
                    p.push(Pt::fix(*q, Kind::Bezier));
                }
                close(p);
            }
            out.push("ret 1".into());
        }
        "roundrect" => {
            let [a, b, wh] = pts[..] else { return Err(Fail::Bad) };
            let wh = if wh.0 < 0 || wh.1 < 0 {
                hit(clause::GDI_PATH_CURVE);
                if sl.ext.map.gmode != 1 || !sl.ext.map.identity() {
                    return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
                }
                let (Some(w), Some(h)) = (wh.0.checked_abs(), wh.1.checked_abs()) else {
                    return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
                };
                // rrneg-0..3: take each diameter's magnitude before shrinking it to the box.
                hit(clause::GDI_PATH_ROUNDABS);
                (w, h)
            } else { wh };
            hit(clause::GDI_PATH_ROUNDRECT);
            let (l, r) = (a.0.min(b.0), a.0.max(b.0));
            let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
            let c = round_rect_points((l, t, r, bt), wh, sl.ext.arcdir == 2);
            for (i, q) in c.iter().enumerate() {
                p.push(Pt::fix(*q, if i == 0 { Kind::Move } else if i % 4 == 0 { Kind::Line } else { Kind::Bezier }));
            }
            close(p);
            out.push("ret 1".into());
        }
        "arc" | "arcto" | "pie" | "chord" => {
            let [mut a, mut b, mut rs, mut re] = pts[..] else { return Err(Fail::Bad) };
            if sl.ext.map.path_sixteenths() {
                // MEASURED (golden path arcfix-*, all 96 byte-exact): GM_COMPATIBLE rounds the
                // box and the radials to whole device pixels, halves up, before the integer
                // arc construction — not an approximation but the mode's integer precision
                for q in [&mut a, &mut b, &mut rs, &mut re] {
                    *q = (sixteenths_to_pixel(q.0), sixteenths_to_pixel(q.1));
                }
            }
            let (l, r) = (a.0.min(b.0), a.0.max(b.0));
            let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
            hit(clause::GDI_PATH_ARC);
            let Some(arc) = super::gdiarc::arc((l, t, r, bt), rs, re, sl.ext.arcdir == 2) else {
                if t0 != "arc" {
                    // Degenerate transformed axes of a nonempty logical box.
                    return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
                }
                // MEASURED (curve-24, curve-30): an empty box records nothing, the call succeeds
                out.push("ret 1".into());
                return Ok(true);
            };
            if t0 == "arcto" {
                start(p, sl.ext.pos);
                p.push(Pt::fix(arc.start, Kind::Line));
            } else {
                // (a new figure, replacing a lone MoveToEx as PolyBezier does)
                if p.last().is_some_and(|l| l.kind == Kind::Move) {
                    p.pop();
                }
                p.push(Pt::fix(arc.start, Kind::Move));
            }
            for g in &arc.beziers {
                for q in g {
                    p.push(Pt::fix(*q, Kind::Bezier));
                }
            }
            match t0 {
                "pie" => {
                    p.push(Pt::fix(arc.middle, Kind::Line));
                    close(p);
                }
                "chord" => close(p),
                "arcto" => {
                    let last = p.last().ok_or(Fail::Bad)?;
                    sl.ext.pos = (last.x.round(), last.y.round());
                }
                _ => {}
            }
            out.push("ret 1".into());
        }
        _ => return Err(Fail::Unmodeled(open::GDI_PATH_CURVE)),
    }
    Ok(true)
}

/// StrokePath's lines (MEASURED): the flattened path's lines in 28.4 (GDI.LINE.GIQ; whole points
/// give the integer lines), each figure closed where PT_CLOSEFIGURE says
fn stroke(sl: &mut Slot, p: &[Pt]) -> Res<()> {
    let fix = |q: &Pt| Fix28(i64::from(q.x.0), i64::from(q.y.0));
    let mut fig_start = Fix28(0, 0);
    let mut prev = Fix28(0, 0);
    for q in &flatten(p)? {
        let at = fix(q);
        match q.kind {
            Kind::Move => {
                fig_start = at;
                sl.ext.dash = 0;
            }
            Kind::Bezier => return Err(Fail::Bad),
            Kind::Line => {
                sl.line_fix(prev, at)?;
                if q.close {
                    sl.line_fix(at, fig_start)?;
                }
            }
        }
        prev = at;
    }
    Ok(())
}

/// Ellipse outside a path (MEASURED, GDI.SHAPE.ELLIPSEPEN, lines ellipse-frame-* 169 of 169,
/// ellipse-both-* 169 of 169): the path's Ellipse (counterclockwise), with the null brush
/// stroked as StrokePath strokes it, else filled and outlined as StrokeAndFillPath does
pub fn ellipse_shape(sl: &mut Slot, a: (i32, i32), b: (i32, i32), filled: bool) -> Res<()> {
    let (l, r) = (a.0.min(b.0), a.0.max(b.0));
    let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
    hit(clause::GDI_SHAPE_ELLIPSEPEN);
    let Some(c) = ellipse_points(l, t, r, bt, false) else {
        // A zero device extent or exactly half the 28.4 period produces no figure.
        return Ok(());
    };
    let mut p = vec![Pt::fix(c[0], Kind::Move)];
    for q in &c[1..] {
        p.push(Pt::fix(*q, Kind::Bezier));
    }
    if let Some(last) = p.last_mut() {
        last.close = true;
    }
    draw_shape(sl, &p, filled)
}

/// RoundRect outside a path (GDI.SHAPE.ROUNDPEN): the path's RoundRect (counterclockwise)
/// stroked, or filled and outlined, as ellipse_shape does
pub fn round_rect_shape(sl: &mut Slot, a: (i32, i32), b: (i32, i32), wh: (i32, i32), filled: bool) -> Res<()> {
    let (l, r) = (a.0.min(b.0), a.0.max(b.0));
    let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
    if r == l || bt == t || wh.0 < 0 || wh.1 < 0 || a.0 > b.0 || a.1 > b.1 {
        // (empty or inverted boxes, negative corners: not measured outside a path)
        return Err(Fail::Unmodeled(open::GDI_SHAPE_CURVE));
    }
    if wh.0 == 0 || wh.1 == 0 {
        // MEASURED (arcpath-25/48/90 for the recording): a corner 0 wide or high is Rectangle
        hit(clause::GDI_SHAPE_CURVE);
        let (rr, bb) = (r.saturating_sub(1), bt.saturating_sub(1));
        let c = [(rr, t), (l, t), (l, bb), (rr, bb)];
        let mut p: Vec<Pt> = c.iter().enumerate().map(|(i, q)| Pt::int(*q, if i == 0 { Kind::Move } else { Kind::Line })).collect();
        if let Some(last) = p.last_mut() {
            last.close = true;
        }
        return draw_shape(sl, &p, filled);
    }
    hit(clause::GDI_SHAPE_ROUNDPEN);
    let c = round_rect_points((l, t, r, bt), wh, false);
    let mut p: Vec<Pt> = c.iter().enumerate().map(|(i, q)| Pt::fix(*q, if i == 0 { Kind::Move } else if i % 4 == 0 { Kind::Line } else { Kind::Bezier })).collect();
    if let Some(last) = p.last_mut() {
        last.close = true;
    }
    draw_shape(sl, &p, filled)
}

/// Arc, ArcTo, Pie or Chord outside a path (GDI.SHAPE.CURVE): the path's figure of the box
/// from radial rs to radial re, stroked (Arc, ArcTo — never filled) or filled and outlined
/// (Pie, Chord); Arc and ArcTo leave the position at the arc's end
pub fn arc_shape(sl: &mut Slot, t0: &str, bx: ((i32, i32), (i32, i32)), rs: (i32, i32), re: (i32, i32), filled: bool) -> Res<()> {
    let (a, b) = bx;
    let (l, r) = (a.0.min(b.0), a.0.max(b.0));
    let (t, bt) = (a.1.min(b.1), a.1.max(b.1));
    hit(clause::GDI_SHAPE_CURVE);
    let Some(arc) = super::gdiarc::arc((l, t, r, bt), rs, re, sl.ext.arcdir == 2) else {
        if t0 != "arc" {
            return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
        }
        // MEASURED (curve-24, curve-30): an empty box draws nothing, the call succeeds
        return Ok(());
    };
    let mut p = Vec::new();
    if t0 == "arcto" {
        p.push(Pt::int(sl.ext.pos, Kind::Move));
        p.push(Pt::fix(arc.start, Kind::Line));
    } else {
        p.push(Pt::fix(arc.start, Kind::Move));
    }
    for g in &arc.beziers {
        for q in g {
            p.push(Pt::fix(*q, Kind::Bezier));
        }
    }
    match t0 {
        "pie" => {
            p.push(Pt::fix(arc.middle, Kind::Line));
            if let Some(last) = p.last_mut() {
                last.close = true;
            }
        }
        "chord" => {
            if let Some(last) = p.last_mut() {
                last.close = true;
            }
        }
        _ => {}
    }
    if t0 == "arcto" {
        // MEASURED (lines arcto-*): the position is the arc's end rounded down;
        // Arc itself leaves the position alone
        let last = p.last().ok_or(Fail::Bad)?;
        sl.ext.pos = (last.x.floor(), last.y.floor());
    }
    draw_shape(sl, &p, filled && matches!(t0, "pie" | "chord"))
}

fn draw_shape(sl: &mut Slot, p: &[Pt], filled: bool) -> Res<()> {
    if !filled {
        return stroke(sl, p);
    }
    let figs = figures(p)?;
    for q in super::rgn::fix_polygon_rows(&figs, sl.ext.polyfill == 2, 0..sl.s.h).rects() {
        sl.fill_shape(q.0, q.1, q.2, q.3)?;
    }
    for f in &figs {
        for i in 0..f.len() {
            let (a, b) = (f[i], f[(i + 1) % f.len()]);
            sl.line_fix(Fix28(i64::from(a.0), i64::from(a.1)), Fix28(i64::from(b.0), i64::from(b.1)))?;
        }
    }
    Ok(())
}

/// v (7 - 4 sqrt 2) / q rounded down (v >= 0, q > 0): the inset of a Bézier's control point,
/// 1 - 4/3 (sqrt 2 - 1) = (7 - 4 sqrt 2) / 3 of a radius, exactly (MEASURED, GDI.PATH.ELLIPSE:
/// the irrational's floor at every size, path ellipsebig-* ellipsebigpx-*, where a decimal
/// 0.5522847498 floors apart from 82800 pixels on).
/// K = floor(2^68 (7 - sqrt(32))) is a fixed-point lower bound.
/// For C = 7 - sqrt(32), m = floor(C v), d = 7 v - m and v > 0, the integer d^2 - 32 v^2
/// is at least 1. Therefore C v - m > 1/(14 v), which exceeds v/2^68 for every positive i32.
/// The lower bound K v / 2^68 cannot cross an integer, so it gives exactly m; dividing m by
/// the positive integer q then gives floor(C v / q). The product fits u128 and m fits u64.
pub fn inset_floor(v: i32, q: i32) -> i32 {
    if v <= 0 || q <= 0 {
        return 0;
    }
    const FACTOR: u128 = 0x157d86660310cdbdd3;
    let floor = u64::try_from(u128::from(v.unsigned_abs()).saturating_mul(FACTOR) >> 68).unwrap_or(u64::MAX);
    i32::try_from(floor.div_euclid(u64::from(q.unsigned_abs()))).unwrap_or(i32::MAX)
}

/// rounded up: the floor plus one (the value irrational) but at 0
pub fn inset_ceil(v: i32, q: i32) -> i32 {
    inset_floor(v, q).saturating_add(i32::from(v > 0))
}

/// the inset of a side of either sign (a box's 32-bit width past 2^31 comes out negative):
/// v (7 - 4 sqrt 2) / 6 rounded down, or up
fn signed_inset(v: i32, up: bool) -> i32 {
    let floor = if v >= 0 { inset_floor(v, 6) } else { inset_floor(v.saturating_neg(), 6).saturating_add(1).saturating_neg() };
    floor.saturating_add(i32::from(up && v != 0))
}

/// Round an integer to binary32 precision. The largest positive result is 2^31.
fn single_precision_integer(v: i32) -> i64 {
    let shift = v.unsigned_abs().checked_ilog2().unwrap_or(0).saturating_sub(23);
    let step = 1_i64 << shift;
    let magnitude = i64::from(v.unsigned_abs());
    let q = magnitude / step;
    let remainder = magnitude % step;
    let up = remainder.saturating_mul(2) > step || (remainder.saturating_mul(2) == step && q % 2 == 1);
    let rounded = q.saturating_add(i64::from(up)).saturating_mul(step);
    if v < 0 { rounded.saturating_neg() } else { rounded }
}

/// GM_COMPATIBLE first rounds both corners to whole device pixels, halves up.
pub fn sixteenths_to_pixel(v: i32) -> i32 {
    i32::try_from(single_precision_integer(v).saturating_add(8).div_euclid(16))
        .unwrap_or(i32::MAX)
}

/// GetPath converts a device 28.4 component back to the logical LONG.
pub fn sixteenths_to_logical(v: i32) -> i32 {
    i32::try_from(single_precision_integer(v)).unwrap_or(i32::MIN)
}

/// one axis of Ellipse's box in 28.4 (MEASURED, GDI.PATH.ELLIPSE, path ellipsewrap-*
/// ellipsebigpx-* ellipseedge-*): the ordered ends times 16 to 32 bits and their width W = 16 hi
/// - 16 lo to 32 bits; the box (16 lo, 16 hi - 16) where W > 0, (16 lo - 16, 16 hi) where W < 0;
/// None (no figure) where W is 0 or -2^31
fn ellipse_axis(lo: i32, hi: i32) -> Option<(i32, i32)> {
    let (a, b) = (lo.wrapping_mul(16), hi.wrapping_mul(16));
    let w = b.wrapping_sub(a);
    match w {
        0 | i32::MIN => None,
        w if w > 0 => Some((a, b.wrapping_sub(16))),
        _ => Some((a.wrapping_sub(16), b)),
    }
}

/// Ellipse's 13 points in 28.4 (GDI.PATH.ELLIPSE): four Béziers around (l, t) - (r - 1, b - 1)
/// (l <= r, t <= b) from the right end of the middle row, counterclockwise or (cw) clockwise;
/// GDI's arithmetic is 32-bit: a box past the 28.4 range wraps (ellipse_axis), the centre the
/// near side plus half the side (truncated); None where the box records no figure
pub fn ellipse_points(l: i32, t: i32, r: i32, bt: i32, cw: bool) -> Option<[(i32, i32); 13]> {
    let ((fl, fr), (ft, fb)) = (ellipse_axis(l, r)?, ellipse_axis(t, bt)?);
    let (vx, vy) = (fr.wrapping_sub(fl), fb.wrapping_sub(ft));
    let (cx, cy) = (fl.wrapping_add(vx / 2), ft.wrapping_add(vy / 2));
    // (half the axis times the factor: the whole axis over 6)
    let (dx, dy) = (signed_inset(vx, false), signed_inset(vy, !cw));
    let (xp, xm, ym, yp) = (fr.wrapping_sub(dx), fl.wrapping_add(dx), ft.wrapping_add(dy), fb.wrapping_sub(dy));
    let mut c = [(fr, cy), (fr, ym), (xp, ft), (cx, ft), (xm, ft), (fl, ym), (fl, cy), (fl, yp), (xm, fb), (cx, fb), (xp, fb), (fr, yp), (fr, cy)];
    if cw {
        for q in c.iter_mut() {
            q.1 = ft.wrapping_add(fb).wrapping_sub(q.1);
        }
    }
    Some(c)
}

/// RoundRect's 16 points in 28.4 (MEASURED, GDI.PATH.ROUNDRECT, path rrgrid-* arcpath-* curve-*
/// 240 of 240 GetPath): the box (l, t) - (r - 1, b - 1) as Ellipse's; each corner's radius its
/// width (height) times 8, shrunk as the box is, (W - 1) / W, to the nearest 1/16 pixel (halves
/// up), at most half the box; from the right side's upper end counterclockwise (the lower end
/// clockwise, mirrored), each corner a quarter of Ellipse's (its control points the radius
/// times 1 - 4/3 (sqrt 2 - 1) in, rounded as Ellipse rounds them), the sides lines
pub fn round_rect_points(bx: (i32, i32, i32, i32), wh: (i32, i32), cw: bool) -> [(i32, i32); 16] {
    let (l, t, r, bt) = bx;
    let (fl, fr, ft, fb) = (l * 16, (r - 1) * 16, t * 16, (bt - 1) * 16);
    // (d * 8 * (n - 1) / n, halves up)
    let radius = |d: i32, n: i32, half: i32| -> i32 {
        let (d, n) = (i64::from(d), i64::from(n.max(1)));
        let v = (2 * d * 8 * (n - 1) + n).div_euclid(2 * n);
        i32::try_from(v).unwrap_or(i32::MAX).min(half)
    };
    let (rx, ry) = (radius(wh.0, r - l, (fr - fl) / 2), radius(wh.1, bt - t, (fb - ft) / 2));
    let ix = inset_floor(rx, 3);
    let iy = if cw { inset_floor(ry, 3) } else { inset_ceil(ry, 3) };
    let mut c = [(fr, ft + ry), (fr, ft + iy), (fr - ix, ft), (fr - rx, ft), (fl + rx, ft), (fl + ix, ft), (fl, ft + iy), (fl, ft + ry), (fl, fb - ry), (fl, fb - iy), (fl + ix, fb), (fl + rx, fb), (fr - rx, fb), (fr - ix, fb), (fr, fb - iy), (fr, fb - ry)];
    if cw {
        for q in c.iter_mut() {
            q.1 = ft + fb - q.1;
        }
    }
    c
}

/// MoveToEx in a path: a new figure at the point (a lone PT_MOVETO is replaced by the next)
fn record_move(p: &mut Vec<Pt>, at: (i32, i32)) -> Res<bool> {
    hit(clause::GDI_PATH_MOVETO);
    if p.last().is_some_and(|l| l.kind == Kind::Move) {
        p.pop();
    }
    p.push(Pt::int(at, Kind::Move));
    Ok(true)
}

fn append_contours(widened: &mut Vec<Pt>, contours: Vec<Vec<(i64, i64)>>) -> Res<()> {
    for contour in contours {
        for (i, &(x, y)) in contour.iter().enumerate() {
            let kind = if i == 0 { Kind::Move } else { Kind::Line };
            widened.push(Pt {
                x: Fix(i32::try_from(x).ok().ok_or(Fail::Unmodeled(open::GDI_PATH_WIDEN))?),
                y: Fix(i32::try_from(y).ok().ok_or(Fail::Unmodeled(open::GDI_PATH_WIDEN))?),
                kind,
                close: i.wrapping_add(1) == contour.len(),
            });
        }
    }
    Ok(())
}

fn widened_four_points(p: &[Pt], stroke: &super::gdiline::Pen, limit: f32) -> Option<Vec<Vec<(i64, i64)>>> {
    if super::arch() != 32 {
        return None;
    }
    let [a, b, c, d] = p else { return None };
    if a.kind != Kind::Move || [b, c, d].iter().any(|q| q.kind != Kind::Line)
        || a.close || b.close || c.close
    {
        return None;
    }
    let points = [a, b, c, d].map(|q| (i64::from(q.x.0), i64::from(q.y.0)));
    if !d.close {
        if let Some(contours) = super::gdiwide::open_miter(points, stroke, limit) {
            hit(clause::GDI_PATH_WIDENMITER);
            Some(contours)
        } else {
            let contours = super::gdiwide::open_join(points, stroke)?;
            hit(clause::GDI_PATH_WIDENJOIN);
            Some(contours)
        }
    } else if matches!(stroke, super::gdiline::Pen::Ext { style: 0x10200, width: 3, .. }) {
        let contours = super::gdiwide::flat_round_rectangle(&points)?;
        hit(clause::GDI_PATH_WIDENRECT);
        Some(contours)
    } else {
        let contours = super::gdiwide::joined_rectangle(points, stroke, limit)?;
        hit(clause::GDI_PATH_WIDENRECTJOIN);
        Some(contours)
    }
}

/// Restrict the tangent rule to one complete Ellipse and two flattened
/// edges per quadrant. A pre-flattened path no longer has these tangents.
fn widened_ellipse(p: &[Pt], stroke: &super::gdiline::Pen) -> Option<Vec<Vec<(i64, i64)>>> {
    let [right, _, _, a, _, _, left, _, _, b, _, _, last] = p else { return None };
    if super::arch() != 32 || right.kind != Kind::Move || !last.close
        || p.iter().skip(1).any(|q| q.kind != Kind::Bezier)
        || p.iter().take(12).any(|q| q.close)
    {
        return None;
    }
    let cw = a.y.0 > b.y.0;
    let (top, bottom) = if cw { (b, a) } else { (a, b) };
    let canonical = ellipse_points(left.x.exact()?, top.y.exact()?,
        right.x.exact()?.checked_add(1)?, bottom.y.exact()?.checked_add(1)?, cw)?;
    let vertices: Vec<_> = flatten(p).ok()?.iter().map(|q| (i64::from(q.x.0), i64::from(q.y.0))).collect();
    let flat = vertices.as_slice();
    let &[_, m0, e0, m1, e1, m2, e2, m3, e3] = flat else { return None };
    if !p.iter().map(Pt::at).eq(canonical)
        || !flat.iter().step_by(2).copied().eq(canonical.into_iter().step_by(3).map(|(x, y)| (i64::from(x), i64::from(y))))
    {
        return None;
    }
    super::gdiwide::widen_ellipse([[m0, e0], [m1, e1], [m2, e2], [m3, e3]], cw, stroke)
}

/// FlattenPath: each Bézier's points replaced by its lines (GDI.PATH.FLATTENHFD), a closed
/// Bézier's last line keeping PT_CLOSEFIGURE
fn flatten(p: &[Pt]) -> Res<Vec<Pt>> {
    let mut o: Vec<Pt> = Vec::with_capacity(p.len());
    let mut i = 0;
    while i < p.len() {
        let q = p[i];
        if q.kind != Kind::Bezier {
            o.push(q);
            i = i.wrapping_add(1);
            continue;
        }
        // (from the Bézier's own start point, not the flattened one before)
        let (Some(from), Some(&[c1, c2, c3])) = (i.checked_sub(1).and_then(|j| p.get(j)), p.get(i..i.wrapping_add(3))) else { return Err(Fail::Bad) };
        if [c1, c2, c3].iter().any(|q| q.kind != Kind::Bezier) {
            return Err(Fail::Bad);
        }
        hit(clause::GDI_PATH_FLATTENHFD);
        let Some(line) = super::bezier::flatten([from.at(), c1.at(), c2.at(), c3.at()]) else {
            // (a curve too large for the 32 bit flattener: GDI's 64 bit one, open)
            return Err(Fail::Unmodeled(open::GDI_PATH_CURVE));
        };
        let n = line.len();
        for (j, at) in line.into_iter().enumerate() {
            let mut q = Pt::fix(at, Kind::Line);
            q.close = j.wrapping_add(1) == n && c3.close;
            o.push(q);
        }
        i = i.wrapping_add(3);
    }
    Ok(o)
}

/// a 28.4 point that is a whole pixel; a fractional one (a flattened curve) stroked is open
fn whole(at: (i32, i32)) -> Res<(i32, i32)> {
    match (Fix(at.0).exact(), Fix(at.1).exact()) {
        (Some(x), Some(y)) => Ok((x, y)),
        _ => Err(Fail::Unmodeled(open::GDI_PATH_CURVE)),
    }
}

/// the figures of a closed path (each from its PT_MOVETO), curves flattened, in 28.4
fn figures(p: &[Pt]) -> Res<Vec<Vec<(i32, i32)>>> {
    let mut figs: Vec<Vec<(i32, i32)>> = Vec::new();
    for q in flatten(p)? {
        match q.kind {
            Kind::Move => figs.push(vec![q.at()]),
            Kind::Line | Kind::Bezier => figs.last_mut().ok_or(Fail::Bad)?.push(q.at()),
        }
    }
    Ok(figs)
}

crate::model::words! {
    /// the path commands
    enum PathOp { Beginpath = "beginpath", Endpath = "endpath", Abortpath = "abortpath", Closefig = "closefig", Flatten = "flatten", Widen = "widen", Strokepath = "strokepath", Fillpath = "fillpath", Strokefill = "strokefill", Selclippath = "selclippath", Getpath = "getpath", Pathrgn = "pathrgn", Miter = "miter" }
}

pub fn op(g: &mut Gdi, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok[0].as_str();
    let Some(cmd) = PathOp::parse(t0) else {
        return Ok(false);
    };
    let k = n(op, 1)?;
    let sl = g.slots.get_mut(k as usize).and_then(|s| s.as_mut()).ok_or(Fail::Bad)?;
    let sixteenths = sl.ext.map.path_sixteenths();
    if sl.ext.mapped() && !(sixteenths && matches!(cmd, PathOp::Beginpath | PathOp::Endpath | PathOp::Getpath | PathOp::Abortpath)) {
        return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
    }
    let path = &mut sl.ext.path;
    let ok = match cmd {
        PathOp::Miter => {
            let v: f32 = op.tok.get(2).and_then(|t| t.parse().ok()).ok_or(Fail::Bad)?;
            // MEASURED: a limit below 1 fails and leaves the old value unwritten; the limit is kept
            // as given (10 at first)
            hit(clause::GDI_PATH_MITER);
            if v < 1.0 {
                out.push("miter 0 -1000".into());
            } else {
                out.push(format!("miter 1 {}", (std::mem::replace(&mut sl.ext.miter, v) * 1000.0) as i32));
            }
            return Ok(true);
        }
        PathOp::Beginpath => {
            hit(clause::GDI_PATH_BEGIN);
            if matches!(path, Path::Open(_)) {
                // MEASURED: the points so far are dropped, a new path begins
                hit(clause::GDI_PATH_BEGINAGAIN);
            }
            *path = Path::Open(Vec::new());
            true
        }
        PathOp::Endpath => {
            hit(clause::GDI_PATH_END);
            match std::mem::take(path) {
                Path::Open(mut p) => {
                    // MEASURED: a MoveToEx last in the path starts no figure and is dropped
                    if p.last().is_some_and(|l| l.kind == Kind::Move) {
                        hit(clause::GDI_PATH_ENDMOVE);
                        p.pop();
                    }
                    *path = Path::Closed(p);
                    true
                }
                other => {
                    *path = other;
                    false
                }
            }
        }
        PathOp::Abortpath => {
            hit(clause::GDI_PATH_ABORT);
            *path = Path::None;
            true
        }
        PathOp::Closefig => {
            hit(clause::GDI_PATH_CLOSE);
            match path {
                Path::Open(p) => {
                    // A pending MoveToEx stays available for the next line. CloseFigure
                    // still closes the preceding stroke at its last endpoint (#656).
                    if let Some(end) = p.iter_mut().rfind(|q| q.kind != Kind::Move).filter(|q| !q.close) {
                        end.close = true;
                    } else {
                        hit(clause::GDI_PATH_CLOSEEMPTY);
                    }
                    true
                }
                _ => false,
            }
        }
        PathOp::Getpath => {
            hit(clause::GDI_PATH_GET);
            match path {
                Path::Closed(p) => {
                    out.push(format!("path {}", p.len()));
                    for q in p.iter() {
                        let logical = |v: Fix| {
                            if sixteenths {
                                // A rounded positive 2^31 has LONG's 0x80000000 bit pattern.
                                sixteenths_to_logical(v.0)
                            } else { v.round() }
                        };
                        out.push(format!("pt {} {} {}", logical(q.x), logical(q.y), q.ty()));
                    }
                }
                _ => out.push("path -1".into()),
            }
            return Ok(true);
        }
        PathOp::Flatten => {
            hit(clause::GDI_PATH_FLATTEN);
            match path {
                Path::Closed(p) => {
                    *p = flatten(p)?;
                    true
                }
                _ => false,
            }
        }
        PathOp::Strokepath => {
            hit(clause::GDI_PATH_STROKE);
            let Path::Closed(p) = std::mem::take(path) else {
                out.push("strokepath 0".into());
                return Ok(true);
            };
            stroke(sl, &p)?;
            true
        }
        PathOp::Fillpath | PathOp::Strokefill | PathOp::Selclippath | PathOp::Pathrgn => {
            if !matches!(path, Path::Closed(_)) {
                // (no closed path: the call fails, the DC keeps what it has)
                hit(clause::GDI_PATH_NOPATH);
                out.push(if t0 == "pathrgn" { "pathrgn 0".into() } else { format!("{t0} 0") });
                return Ok(true);
            }
            let Path::Closed(p) = std::mem::take(path) else { unreachable!() };
            let figs = figures(&p)?;
            if figs.is_empty() {
                // The drawing calls consume an empty closed path successfully. Region conversion fails.
                hit(clause::GDI_PATH_EMPTYFILL);
                let drawn = matches!(cmd, PathOp::Fillpath | PathOp::Strokefill);
                out.push(format!("{t0} {}", u8::from(drawn)));
                return Ok(true);
            }
            // MEASURED: the interior is CreatePolygonRgn's region of the figures (each closed) in
            // the DC's fill mode (GDI.RGN.POLYSCAN); the call discards the path
            hit(clause::GDI_PATH_FILL);
            let ints: Option<Vec<Vec<(i32, i32)>>> = figs.iter().map(|f| f.iter().map(|&q| whole(q).ok()).collect()).collect();
            let r = match &ints {
                // (PathToRegion's bound is CreatePolygonRgn's, loose too: golden path loose-41)
                Some(f) if t0 == "pathrgn" || t0 == "selclippath" => super::rgn::polygon(f, sl.ext.polyfill == 2)?,
                Some(f) => super::rgn::polygon_pixels(f, sl.ext.polyfill == 2),
                None => {
                    hit(clause::GDI_PATH_FILLFIX);
                    super::rgn::fix_polygon_pixels(&figs, sl.ext.polyfill == 2)
                }
            };
            match t0 {
                "pathrgn" => {
                    let i = n(op, 2)?;
                    *g.rgns.get_mut(i as usize).ok_or(Fail::Bad)? = Some(r);
                    out.push("pathrgn 1".into());
                    return Ok(true);
                }
                "selclippath" => {
                    let m = n(op, 2)?;
                    let ok = super::gdirgn::select_clip(sl, Some(r), m).is_some();
                    out.push(format!("selclippath {}", ok as u8));
                    return Ok(true);
                }
                _ => {}
            }
            for q in r.rects() {
                sl.fill_shape(q.0, q.1, q.2, q.3)?;
            }
            if t0 == "strokefill" {
                // (StrokeAndFillPath: the outline of every figure, closed)
                let Some(figs) = ints else {
                    // (between pixels: each figure's closed outline in 28.4, GDI.LINE.GIQ, as
                    // StrokePath draws a curve's lines)
                    hit(clause::GDI_PATH_STROKEFILLFIX);
                    for f in &figs {
                        for i in 0..f.len() {
                            let (a, b) = (f[i], f[(i + 1) % f.len()]);
                            sl.line_fix(Fix28(i64::from(a.0), i64::from(a.1)), Fix28(i64::from(b.0), i64::from(b.1)))?;
                        }
                    }
                    out.push(format!("{t0} 1"));
                    return Ok(true);
                };
                for f in &figs {
                    for i in 0..f.len() {
                        sl.line(f[i], f[(i + 1) % f.len()])?;
                    }
                }
            }
            true
        }
        PathOp::Widen => {
            if let Path::Closed(p) = path
                && let Some(contours) = widened_four_points(p, &sl.ext.pen, sl.ext.miter)
            {
                let mut widened = Vec::new();
                append_contours(&mut widened, contours)?;
                *p = widened;
                out.push(format!("{t0} 1"));
                return Ok(true);
            }
            if let Path::Closed(p) = path
                && let Some(contours) = widened_ellipse(p, &sl.ext.pen)
            {
                hit(clause::GDI_PATH_WIDENELLIPSE);
                let mut widened = Vec::new();
                append_contours(&mut widened, contours)?;
                *p = widened;
                out.push(format!("{t0} 1"));
                return Ok(true);
            }
            super::approx(open::GDI_PATH_WIDEN)?;
            let Path::Closed(p) = path else {
                out.push(format!("{t0} {}", u8::from(false)));
                return Ok(true);
            };
            let (width, cap, join) = match super::gdiline::wide_params(&sl.ext.pen) {
                Some((w, c, j, _)) => (w, c, j),
                None => match &sl.ext.pen {
                    super::gdiline::Pen::Plain { width, .. } if *width <= 1 => (16, super::gdiwide::Cap::Round, super::gdiwide::Join::Round),
                    super::gdiline::Pen::Plain { width, .. } => (width.saturating_mul(16), super::gdiwide::Cap::Round, super::gdiwide::Join::Round),
                    super::gdiline::Pen::Ext { .. } | super::gdiline::Pen::Null => return Err(Fail::Unmodeled(open::GDI_PATH_WIDEN)),
                },
            };
            // EXPERIMENT: the widener may flatten curves at a different tolerance than
            // FlattenPath — scale the HFD32 error test while flattening for widening
            let beztol: i64 = std::env::var("KIKIZAKE_BEZTOL").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| if let Ok(v) = std::env::var("WIDEZTOL") { width.saturating_mul(v.parse().unwrap_or(100)) / 16 } else { 100 });
            let flat = super::bezier::with_test_scale(beztol, || flatten(p))?;
            // split into figures at the moves, the close flag on a figure's last point
            let mut figures: Vec<(Vec<(i64, i64)>, bool)> = Vec::new();
            for q in &flat {
                if q.kind == Kind::Move || figures.is_empty() {
                    figures.push((Vec::new(), false));
                }
                let Some((f, cl)) = figures.last_mut() else { continue };
                f.push((i64::from(q.x.0), i64::from(q.y.0)));
                if q.close {
                    *cl = true;
                }
            }
            // EXPERIMENT: win32k's widener appears to merge joints whose segments are short
            // against the pen width (dense flattening vertices on tight curves emit one fan)
            let merge16: i64 = std::env::var("WIDEMERGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            let figures: Vec<(Vec<(i64, i64)>, bool)> = figures
                .into_iter()
                .map(|(f, cl)| {
                    if merge16 <= 0 || f.len() < 3 {
                        return (f, cl);
                    }
                    let thresh = width.saturating_mul(merge16) / 16;
                    let mut out_f: Vec<(i64, i64)> = vec![f[0]];
                    for i in 1..f.len() {
                        let prev = out_f[out_f.len() - 1];
                        let dx = f[i].0 - prev.0;
                        let dy = f[i].1 - prev.1;
                        let last = i == f.len() - 1;
                        if dx * dx + dy * dy >= thresh * thresh || last {
                            out_f.push(f[i]);
                        }
                    }
                    (out_f, cl)
                })
                .collect();
            let mut widened: Vec<Pt> = Vec::new();
            for (f, closed) in &figures {
                let contours = if *closed {
                    super::gdiwide::widen_closed_fixed(f, width, cap, join)
                        .ok_or(Fail::Unmodeled(open::GDI_PEN_WIDE))?
                } else {
                    let Some(c) = super::gdiwide::widen_path_open(f, width, cap, join, sl.ext.miter) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
                    c
                };
                append_contours(&mut widened, contours)?;
            }
            *p = widened;
            true
        }
    };
    out.push(format!("{t0} {}", ok as u8));
    Ok(true)
}
