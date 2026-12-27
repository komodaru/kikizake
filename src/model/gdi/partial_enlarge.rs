//! x86 HALFTONE enlargement with a source rectangle crossing a DIB edge (#655).
use super::{Surf, default_palette, halftone_destbytes, large_double::Checkers};

pub(super) enum Result {
    Unchanged(bool),
    Image(i32, i32, Surf),
}

struct Axis {
    source: i32,
    target: i32,
    n: i32,
    m: i32,
    flip: bool,
}

impl Axis {
    fn new(s: i32, n: i32, t: i32, m: i32) -> Option<Self> {
        let start = |p: i32, k: i32| if k < 0 { p.checked_add(k)?.checked_add(1) } else { Some(p) };
        Some(Self {
            source: start(s, n)?, target: start(t, m)?,
            n: n.checked_abs()?, m: m.checked_abs()?, flip: (n < 0) != (m < 0),
        })
    }

    // Enlargement visits every sample between the two visible endpoints,
    // including when the order is reversed.
    fn visible(&self, first: i32, end: i32, limit: i32) -> Option<std::ops::Range<i32>> {
        let a = self.sample(first)?;
        let b = self.sample(end.checked_sub(1)?)?;
        Some(a.min(b).max(0)..a.max(b).checked_add(1)?.min(limit))
    }

    fn sample(&self, position: i32) -> Option<i32> {
        let offset = position.checked_sub(self.target)?;
        let j = if self.flip { self.m.checked_sub(1)?.checked_sub(offset)? } else { offset };
        let center = j.checked_mul(2)?.checked_add(1)?.checked_mul(self.n)?;
        self.source.checked_add(center.checked_sub(1)?.checked_div(self.m.checked_mul(2)?)?)
    }
}

pub(super) fn transfer(src: &Surf, (sx, sy, sw, sh): (i32, i32, i32, i32),
                       dst: &Surf, (x, y, w, h): (i32, i32, i32, i32)) -> Option<Result> {
    let to_mono = src.bpp == 16 && src.f565 && dst.bpp == 1;
    if src.ddb || dst.ddb || dst.pal != default_palette(dst.bpp)
        || (!to_mono && (src.bpp != dst.bpp || !matches!(src.bpp, 1 | 4 | 8 | 24 | 32) || src.pal != dst.pal))
    {
        return None;
    }
    let a = Axis::new(sx, sw, x, w)?;
    let b = Axis::new(sy, sh, y, h)?;
    let limit = if src.bpp == 32 { 32 } else { 13 };
    if !(1..=limit).contains(&a.m) || !(1..=limit).contains(&b.m)
        || a.n > a.m || b.n > b.m || (a.n == a.m && b.n == b.m)
    {
        return None;
    }
    let xs = a.source.max(0)..src.w.min(a.source.checked_add(a.n)?);
    let ys = b.source.max(0)..src.h.min(b.source.checked_add(b.n)?);
    if xs.len() == usize::try_from(a.n).ok()? && ys.len() == usize::try_from(b.n).ok()? {
        return None;
    }
    let left = a.target.max(0);
    let top = b.target.max(0);
    let right = dst.w.min(a.target.checked_add(a.m)?);
    let bottom = dst.h.min(b.target.checked_add(b.m)?);
    if xs.is_empty() || ys.is_empty() || left >= right || top >= bottom {
        return (src.bpp == 32).then_some(Result::Unchanged(true));
    }
    let xs = a.visible(left, right, src.w)?;
    let ys = b.visible(top, bottom, src.h)?;
    if xs.is_empty() || ys.is_empty() {
        return Some(Result::Unchanged(false));
    }
    let source = (!to_mono).then(|| Checkers::new(src, xs.clone(), ys.clone()));
    let valid = |x, y| xs.contains(&x) && ys.contains(&y);
    let mut image = Surf::new(right.checked_sub(left)?, bottom.checked_sub(top)?, dst.bpp, false, true, dst.pal.clone());
    for py in top..bottom {
        let qy = b.sample(py)?;
        for px in left..right {
            let i = px.checked_sub(left)?;
            let qx = a.sample(px)?;
            let value = if valid(qx, qy) {
                if let Some(colors) = &source {
                    let [blue, green, red, _] = colors.pixel(qx, qy)?.to_le_bytes();
                    halftone_destbytes(dst, [blue, green, red], px, py)
                } else {
                    super::mono_stretch::screen565(src.get(qx, qy), px, py)?
                }
            } else if dst.bpp == 4 {
                let mate = left.checked_add(i ^ 1)?;
                if mate < right && valid(a.sample(mate)?, qy) { 15 } else { 0 }
            } else if dst.topdown && matches!(dst.bpp, 1 | 8) {
                dst.get(px, py)
            } else {
                0
            };
            image.set(i, py.checked_sub(top)?, value);
        }
    }
    Some(Result::Image(left, top, image))
}
