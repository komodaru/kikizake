//! The model of runner/gditext.c's ops (spec/gditext.txt): the text state of a DC (alignment,
//! character extra), ExtTextOut's rectangle and runs of the suite's private
//! fonts. Linked-font coverage is limited to the measured strikes below.
//!
//! Sources (Microsoft Learn): "SetTextAlign", "SetTextCharacterExtra", "ExtTextOutA",
//! "TextOutA", "CreateFontA", "GetTextMetrics", "GetTextExtentPoint32", "GetCharWidth32",
//! "GetCharABCWidths", "GetGlyphOutline", "GetTextFace".

use crate::spec::{clause, open};
use super::gdi::Gdi;
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::hit;
use super::gdifont::{self, Slant, TextFont, Weight};

fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}

/// a text token's characters ('_' a space); None past ASCII (the code page is not modelled)
fn chars(t: &str) -> Option<Vec<u32>> {
    t.bytes().map(|b| if b == b'_' { Some(0x20) } else if b.is_ascii() { Some(b as u32) } else { None }).collect()
}

/// ExtTextOut of no text: ETO_OPAQUE's rectangle in the background colour (GDI.TEXT.NOTEXT)
fn draw_notext(sl: &mut super::gdi::Slot, o: i64, rect: (i32, i32, i32, i32)) {
    if o & 2 == 0 {
        return;
    }
    hit(clause::GDI_TEXT_OPAQUE);
    let (l, t, r, b) = rect;
    if l > r || t > b {
        // (MEASURED: succeeds; the rectangle's corners in either order)
        hit(clause::GDI_TEXT_OPAQUEORDER);
    }
    let (l, r, t, b) = (l.min(r), l.max(r), t.min(b), t.max(b));
    let v = sl.s.from_rgb(sl.bk);
    for y in t.max(0)..b.min(sl.s.h) {
        for x in l.max(0)..r.min(sl.s.w) {
            if sl.visible(x, y) {
                sl.s.set(x, y, v);
            }
        }
    }
}

/// A linked font is external data, not glyph zero of the selected face.
/// The suite's one missing letter is lowercase e. Only the small set of
/// Windows strikes actually measured is known. Store local *glyph* data:
/// no string, alignment, origin, clipping or surface is part of the key.
struct Linked {
    advance: i64,
    top: i64,
    ink: Ink,
}

enum Ink {
    /// Transparent controls: a 1-bit strike, relative to the pen and the cell top.
    Mask { bits: i64, rows: &'static [u8] },
    /// Equal foreground and opaque background reveal only rows of right overhang.
    /// Never use these as if a complete glyph had been measured.
    Overhang(&'static [i64]),
}

impl Linked {
    fn missing_e(p: &crate::ttf::Parsed, f: TextFont, ascent: i64) -> Option<Self> {
        if crate::ttf::glyph_of(p, u32::from(b'e')) != 0 {
            return None;
        }
        // fill2-1/11/15/17 (and 13 for the extra bold pixel), fillprobe-0/1/3/7/15/18.
        // Matching uses the selected face's ascent, not the nominal lfHeight:
        // 8 and 11 ppem on the same face can give the very same linked strike.
        let bold = f.weight == Weight::Bold;
        let (advance, top, ink) = match (ascent, f.slant, f.weight) {
            (6 | 8, Slant::Italic, _) => (if bold { 5 } else { 4 }, 3, Ink::Mask { bits: 5, rows: &[0b00111, 0b01111, 0b01001, 0b01110] }),
            (8, Slant::Upright, Weight::Normal) => (4, 3, Ink::Mask { bits: 4, rows: &[0b0111, 0b1111, 0b1000, 0b0111] }),
            (12, Slant::Italic, Weight::Normal) => (8, 6, Ink::Mask { bits: 8, rows: &[0x0f, 0x11, 0x11, 0x3f, 0x20, 0x23, 0x1c] }),
            (5, Slant::Upright, Weight::Normal) => (3, 3, Ink::Overhang(&[0, 1, 2])),
            (12, Slant::Italic, Weight::Bold) => (7, 5, Ink::Overhang(&[0, 1, 2, 4])),
            (13, Slant::Upright, Weight::Normal) | (18, Slant::Italic, Weight::Bold) => (8, 0, Ink::Overhang(&[])),
            (14, Slant::Upright, Weight::Normal) => (7, 0, Ink::Overhang(&[])),
            _ => return None,
        };
        Some(Self { advance, top, ink })
    }

    /// The small linked strike aligns its own 7 + 2 cell to the
    /// reference point (fillprobe-14 and -22), not the selected face's.
    fn cell_top(&self, y: i64, reference: i64, align: i64) -> Option<i64> {
        if matches!(self.ink, Ink::Mask { bits: 5, .. }) {
            match align & 24 {
                8 => return reference.checked_sub(9),
                24 => return reference.checked_sub(7),
                _ => {}
            }
        }
        Some(y)
    }

    fn paint(&self, f: TextFont, pen: i64, y: i64, out: &mut Vec<(i64, i64)>) -> Option<()> {
        let top = y.checked_add(self.top)?;
        match self.ink {
            Ink::Mask { bits, rows } => {
                let bold = f.weight == Weight::Bold;
                for (dy, row) in rows.iter().enumerate() {
                    let y = top.checked_add(i64::try_from(dy).ok()?)?;
                    for i in 0..bits {
                        if row & (1 << i) != 0 {
                            let x = pen.checked_add(bits)?.checked_sub(1)?.checked_sub(i)?;
                            out.push((x, y));
                            if bold {
                                out.push((x.checked_add(1)?, y));
                            }
                        }
                    }
                }
            }
            Ink::Overhang(rows) => {
                for &dy in rows {
                    out.push((pen.checked_add(self.advance)?, top.checked_add(dy)?));
                }
            }
        }
        Some(())
    }
}

/// Width APIs on the selected face keep their .notdef result. String APIs
/// instead advance by the linked strike for missing characters.
struct Run {
    advances: Vec<i64>,
    width: i64,
    height: i64,
    ascent: i64,
    link: Option<Linked>,
}

impl Run {
    fn of(p: &crate::ttf::Parsed, f: TextFont, text: &[u32], extra: i64) -> Option<Self> {
        let (mut advances, mut width, height, ascent) = gdifont::layout(p, f, text, extra)?;
        let link = if text.contains(&u32::from(b'e')) { Linked::missing_e(p, f, ascent) } else { None };
        if let Some(glyph) = &link {
            // The linked face is external: only the recorded strikes are
            // known, not the font-selection rule or all of its ink.
            hit(clause::GDI_TEXT_FONT);
            for (&c, w) in text.iter().zip(&mut advances) {
                if c == u32::from(b'e') {
                    *w = gdifont::with_extra(glyph.advance, extra, f.slant == Slant::Italic);
                }
            }
            width = advances.iter().try_fold(0i64, |x, w| x.checked_add(*w))?;
        }
        Some(Self { advances, width, height, ascent, link })
    }

    fn pixels(&self, p: &crate::ttf::Parsed, f: TextFont, text: &[u32], x: i64, y: i64, link_y: i64, same_opaque: bool) -> Option<Vec<(i64, i64)>> {
        let Some(link) = &self.link else {
            return gdifont::string_pixels(p, f, text, x, y, &self.advances, self.ascent);
        };
        let mut out = Vec::new();
        let mut pen = x;
        for (&c, &w) in text.iter().zip(&self.advances) {
            if c == u32::from(b'e') {
                if matches!(link.ink, Ink::Overhang(_)) && !same_opaque {
                    return None; // no transparent probe of this strike
                }
                link.paint(f, pen, link_y, &mut out)?;
            } else {
                out.extend(gdifont::text_pixels(p, f, &[c], pen, y)?);
            }
            pen = pen.checked_add(w)?;
        }
        Some(out)
    }
}

type Bounds = (i64, i64, i64, i64);

fn coordinate(v: i64) -> Res<i32> {
    let Ok(n) = i32::try_from(v) else { return Err(Fail::Bad) };
    Ok(n)
}

fn background(sl: &mut super::gdi::Slot, (mut l, mut t, mut r, mut b): Bounds, clip: Option<Bounds>) -> Res<()> {
    if let Some((cl, ct, cr, cb)) = clip {
        (l, t, r, b) = (l.max(cl), t.max(ct), r.min(cr), b.min(cb));
    }
    let v = sl.s.from_rgb(sl.bk);
    let clamp = |x: i64, max: i32| coordinate(x.clamp(0, i64::from(max)));
    let xs = clamp(l, sl.s.w)?..clamp(r, sl.s.w)?;
    for y in clamp(t, sl.s.h)?..clamp(b, sl.s.h)? {
        for x in xs.clone() {
            if sl.visible(x, y) {
                sl.s.set(x, y, v);
            }
        }
    }
    Ok(())
}

/// TextOut and ExtTextOut: ETO_OPAQUE fills the supplied rectangle *in
/// addition to* an opaque background mode's cell. Both respect ETO_CLIPPED.
/// The linked run fills its advance box; its actual ink can extend beyond.
fn draw(sl: &mut super::gdi::Slot, p: &crate::ttf::Parsed, f: TextFont, x: i64, y: i64, text: &[u32], o: i64, rect: Option<(i32, i32, i32, i32)>) -> Res<()> {
    let unm = || Fail::Unmodeled(open::GDI_TEXT_FONT);
    let align = sl.ext.align;
    let run = Run::of(p, f, text, sl.ext.extra).ok_or_else(unm)?;
    let (sx, sy) = if align & 1 != 0 { (i64::from(sl.ext.pos.0), i64::from(sl.ext.pos.1)) } else { (x, y) };
    let x = sx.checked_sub(match align & 6 {
        2 => run.width,
        6 => run.width.checked_add(1).ok_or(Fail::Bad)? / 2,
        _ => 0,
    }).ok_or(Fail::Bad)?;
    let y = sy.checked_sub(match align & 24 {
        8 => run.height,
        24 => run.ascent,
        _ => 0,
    }).ok_or(Fail::Bad)?;
    let bounds = rect.map(|(l, t, r, b)| (i64::from(l.min(r)), i64::from(t.min(b)), i64::from(l.max(r)), i64::from(t.max(b))));
    let clip = bounds.filter(|_| o & 4 != 0);
    if let Some(box_) = bounds.filter(|_| o & 2 != 0) {
        hit(clause::GDI_TEXT_OPAQUE);
        if rect.is_some_and(|(l, t, r, b)| l > r || t > b) {
            hit(clause::GDI_TEXT_OPAQUEORDER);
        }
        background(sl, box_, clip)?;
    }
    if sl.bkmode == 2 {
        let (il, ir) = if run.link.is_some() { (0, run.width) } else { gdifont::ink_span(p, f, text, &run.advances).ok_or_else(unm)? };
        let (_, descent) = gdifont::cell_height(p, f).ok_or_else(unm)?;
        let l = x.checked_add(il.min(0)).ok_or(Fail::Bad)?;
        let r = x.checked_add(run.width.max(ir)).ok_or(Fail::Bad)?;
        let b = y.checked_add(run.ascent).and_then(|v| v.checked_add(descent)).ok_or(Fail::Bad)?;
        background(sl, (l, y, r, b), clip)?;
    }
    hit(clause::GDI_TEXT_DRAW);
    let v = sl.s.from_rgb(sl.text);
    let link_y = match &run.link {
        Some(link) => link.cell_top(y, sy, align).ok_or(Fail::Bad)?,
        None => y,
    };
    for (dx, dy) in run.pixels(p, f, text, x, y, link_y, sl.bkmode == 2 && sl.bk == sl.text).ok_or_else(unm)? {
        if clip.is_some_and(|(l, t, r, b)| dx < l || dx >= r || dy < t || dy >= b) {
            continue;
        }
        if let (Ok(dx), Ok(dy)) = (i32::try_from(dx), i32::try_from(dy)) && sl.visible(dx, dy) {
            sl.s.set(dx, dy, v);
        }
    }
    if align & 1 != 0 {
        let end = sx.checked_add(run.width).ok_or(Fail::Bad)?;
        sl.ext.pos = (coordinate(end)?, coordinate(sy)?);
    }
    Ok(())
}

pub fn op(g: &mut Gdi, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok.first().ok_or(Fail::Bad)?.as_str();
    if t0 == "memfont" {
        // (MEASURED: a font file the suite writes adds one font)
        let b = op.tok.get(1).and_then(|h| super::dwrite::hex(h)).ok_or(Fail::Bad)?;
        let p = crate::ttf::parse(&b).ok_or(Fail::Unmodeled(open::GDI_TEXT_FONT))?;
        hit(clause::GDI_TEXT_MEMFONT);
        g.fonts.push(p);
        out.push("memfont 1".into());
        return Ok(true);
    }
    if !matches!(t0, "font" | "metrics" | "face" | "extent" | "extentex" | "widths" | "abc" | "textout" | "exttext" | "align" | "extra" | "glyph") {
        return Ok(false);
    }
    let k = n(op, 1)?;
    let fonts = &g.fonts;
    let Ok(slot) = usize::try_from(k) else { return Err(Fail::Bad) };
    let sl = g.slots.get_mut(slot).and_then(|s| s.as_mut()).ok_or(Fail::Bad)?;
    let sel = |sl: &super::gdi::Slot| -> Res<(&crate::ttf::Parsed, TextFont)> {
        let f = sl.ext.font.ok_or(Fail::Unmodeled(open::GDI_TEXT_FONT))?;
        if sl.ext.mapped() {
            return Err(Fail::Unmodeled(open::GDI_TEXT_FONT));
        }
        Ok((fonts.get(f.file).ok_or(Fail::Bad)?, f))
    };
    let unm = || Fail::Unmodeled(open::GDI_TEXT_FONT);
    match t0 {
        "align" => {
            let v = n(op, 2)?;
            hit(clause::GDI_TEXT_ALIGN);
            out.push(format!("align {}", std::mem::replace(&mut sl.ext.align, v)));
        }
        "extra" => {
            let v = n(op, 2)?;
            hit(clause::GDI_TEXT_EXTRA);
            out.push(format!("extra {}", std::mem::replace(&mut sl.ext.extra, v)));
        }
        "exttext" if op.tok.len() == 9 || op.tok.len() == 10 => {
            let (o, l, t, r, b) = (n(op, 4)?, n(op, 5)? as i32, n(op, 6)? as i32, n(op, 7)? as i32, n(op, 8)? as i32);
            if sl.ext.mapped() {
                return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
            }
            let text = if op.tok.len() == 10 {
                chars(op.tok.get(9).ok_or(Fail::Bad)?).ok_or_else(unm)?
            } else {
                hit(clause::GDI_TEXT_NOTEXT);
                Vec::new()
            };
            if text.is_empty() {
                draw_notext(sl, o, (l, t, r, b));
            } else {
                let (p, f) = sel(sl)?;
                draw(sl, p, f, n(op, 2)?, n(op, 3)?, &text, o, Some((l, t, r, b)))?;
            }
            out.push("ret 1".into());
        }
        "font" if op.tok.len() >= 9 => {
            let (h, w, e, wt, it, q) = (n(op, 2)?, n(op, 3)?, n(op, 4)?, n(op, 5)?, n(op, 6)?, n(op, 7)?);
            let face = op.tok[8..].join(" ");
            let file = fonts.iter().position(|p| p.family == face).ok_or(unm())?;
            let weight = Weight::of(wt).ok_or(unm())?;
            let slant = Slant::of(it).ok_or(unm())?;
            // (the suite's requests: no width or escapement, CLEARTYPE_QUALITY)
            if (w, e, q) != (0, 0, 3) {
                return Err(unm());
            }
            hit(clause::GDI_TEXT_MEMFONT);
            sl.ext.font = Some(TextFont { file, height: h, weight, slant });
        }
        "face" => {
            let (p, _) = sel(sl)?;
            hit(clause::GDI_TEXT_FACE);
            out.push(format!("face {} {}", p.family.chars().count(), p.family.replace(' ', "_")));
        }
        "metrics" => {
            let (p, f) = sel(sl)?;
            let t = gdifont::metrics(p, f).ok_or(unm())?;
            hit(clause::GDI_TEXT_TM);
            hit(clause::GDI_TEXT_AVE);
            out.push(format!("tm 1 h {} asc {} desc {} int {} ext {} ave {} max {} weight {} over 0 dig 96 96 chars 30 255 31 32 it {} ul 0 st 0 pitch {} charset 0", t.height, t.ascent, t.descent, t.internal, t.external, t.ave, t.max, t.weight, t.italic, t.pitch));
        }
        "widths" | "abc" => {
            let (p, f) = sel(sl)?;
            if f.slant == Slant::Italic {
                hit(clause::GDI_TEXT_ITALIC);
            }
            let (a, b) = (n(op, 2)?, n(op, 3)?);
            if b < a || b - a > 255 || a < 0 || b > 0x7f {
                return Err(unm());
            }
            let mut s = format!("{t0} 1");
            for c in a as u32..=b as u32 {
                if t0 == "widths" {
                    hit(clause::GDI_TEXT_WIDTH);
                    s += &format!(" {}", gdifont::width(p, f, c).ok_or(unm())?);
                } else {
                    let w = gdifont::abc(p, f, c).ok_or(unm())?;
                    hit(match w.black {
                        gdifont::Black::Box => clause::GDI_TEXT_ABC,
                        gdifont::Black::Outside => clause::GDI_TEXT_ABCEMPTY,
                    });
                    s += &format!(" {},{},{}", w.a, w.b, w.c);
                }
            }
            out.push(s);
        }
        "extent" => {
            let (p, f) = sel(sl)?;
            let t = chars(op.tok.get(2).ok_or(Fail::Bad)?).ok_or(unm())?;
            let Run { width: x, height: y, .. } = Run::of(p, f, &t, sl.ext.extra).ok_or(unm())?;
            if sl.ext.extra != 0 {
                hit(clause::GDI_TEXT_EXTRAEXTENT);
            }
            hit(clause::GDI_TEXT_EXTENT);
            out.push(format!("extent 1 {x} {y}"));
        }
        "extentex" => {
            let (p, f) = sel(sl)?;
            let m = n(op, 2)?;
            let t = chars(op.tok.get(3).ok_or(Fail::Bad)?).ok_or(unm())?;
            let Run { advances, width: x, height: y, .. } = Run::of(p, f, &t, sl.ext.extra).ok_or(unm())?;
            let mut dx = Vec::new();
            let mut total = 0i64;
            for w in advances {
                total = total.checked_add(w).ok_or(Fail::Bad)?;
                if total > m {
                    break;
                }
                dx.push(total);
            }
            let fit = dx.len();
            if sl.ext.extra != 0 {
                hit(clause::GDI_TEXT_EXTRAEXTENT);
            }
            hit(clause::GDI_TEXT_EXTENT);
            let mut s = format!("extentex 1 {fit} {x} {y}");
            for v in dx {
                s += &format!(" {v}");
            }
            out.push(s);
        }
        "glyph" => {
            let (p, f) = sel(sl)?;
            if f.slant == Slant::Italic {
                hit(clause::GDI_TEXT_ITALIC);
            }
            let (c, fmt) = (n(op, 2)?, n(op, 3)?);
            let fmt = gdifont::Format::of(fmt).ok_or(unm())?;
            if !(0..0x80).contains(&c) {
                return Err(unm());
            }
            let b = gdifont::glyph(p, f, c as u32, fmt).ok_or(unm())?;
            hit(match fmt {
                gdifont::Format::Metrics | gdifont::Format::Mono => clause::GDI_TEXT_BITMAP,
                gdifont::Format::Gray2 | gdifont::Format::Gray4 | gdifont::Format::Gray8 => clause::GDI_TEXT_GRAY,
            });
            out.push(format!("glyph {} {} {} {} {} {} 0", b.size, b.black.0, b.black.1, b.origin.0, b.origin.1, b.inc));
            if !b.bytes.is_empty() {
                out.push(b.bytes.iter().map(|x| format!("{x:02x}")).collect());
            }
        }
        "textout" if sl.ext.font.is_some() => {
            let (p, f) = sel(sl)?;
            if sl.ext.mapped() {
                return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
            }
            let (x, y) = (n(op, 2)?, n(op, 3)?);
            let t = chars(op.tok.get(4).ok_or(Fail::Bad)?).ok_or(unm())?;
            draw(sl, p, f, x, y, &t, 0, None)?;
            out.push("ret 1".into());
        }
        _ => return Err(unm()),
    }
    Ok(true)
}
