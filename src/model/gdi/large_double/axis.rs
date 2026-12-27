//! GDI.STRETCH.HALFTONE (#655). Separable enlargement with 8192 shares.
use std::sync::LazyLock;

const UNIT: u64 = 1_000_000;
const ROOT: u64 = 1_414_214;

fn nearest(num: u64, den: u64) -> u64 {
    num.wrapping_add(den / 2).checked_div(den).unwrap_or_default()
}

// log2(i / 1000) in Q48 for 1000 <= i <= 10000. Keep the mantissa in
// [1, 2) in Q63 so the square fits u128. Each square gives the next bit.
fn log2_q48(i: u64) -> u128 {
    let mut x = (u128::from(i) << 63) / 1000;
    let mut bits = 0u128;
    while x >= 1 << 64 {
        bits = bits.wrapping_add(1);
        x >>= 1;
    }
    for _ in 0..48 {
        x = x.wrapping_mul(x) >> 63;
        let carry = x >> 64;
        bits = (bits << 1) | carry;
        x >>= carry;
    }
    bits
}

// L[i - 1000] = round(10^6 log10(i / 1000)), including both endpoints.
static LOG: LazyLock<Vec<u64>> = LazyLock::new(|| {
    let den = log2_q48(10000);
    (1000..=10000).map(|i| {
        let num = log2_q48(i).wrapping_mul(u128::from(UNIT)).wrapping_add(den / 2);
        u64::try_from(num.checked_div(den).unwrap_or_default()).unwrap_or_default()
    }).collect()
});

fn entry(index: usize) -> u64 {
    LOG.get(index).copied().unwrap_or(UNIT)
}

// The log is nonpositive. Carry its magnitude through the power operation.
fn neg_log(mut x: u64) -> u64 {
    let mut e = 0u64;
    while x < UNIT {
        x = x.wrapping_mul(10);
        e = e.wrapping_add(UNIT);
    }
    let i = usize::try_from((x / 1000).wrapping_sub(1000)).unwrap_or_default();
    let a = entry(i);
    let gap = entry(i.wrapping_add(1)).wrapping_sub(a);
    e.wrapping_sub(a).wrapping_sub(nearest(gap.wrapping_mul(x % 1000), 1000))
}

fn exp_neg(mut y: u64) -> u64 {
    let mut divisor = 1u64;
    while y >= UNIT {
        y = y.wrapping_sub(UNIT);
        divisor = divisor.wrapping_mul(10);
    }
    if y == 0 {
        return nearest(UNIT, divisor);
    }
    divisor = divisor.wrapping_mul(10);
    let target = UNIT.wrapping_sub(y);
    let i = LOG.partition_point(|&a| a <= target).wrapping_sub(1);
    let a = entry(i);
    let gap = entry(i.wrapping_add(1)).wrapping_sub(a);
    let base = 1000u64.wrapping_add(u64::try_from(i).unwrap_or_default());
    let num = base.wrapping_mul(gap).wrapping_add(target.wrapping_sub(a));
    nearest(num.wrapping_mul(1000), gap.wrapping_mul(divisor))
}

fn kernel(u: u64) -> u64 {
    if u >= UNIT {
        return 0;
    }
    if u == UNIT / 2 {
        return UNIT / 2;
    }
    let log = neg_log(UNIT.wrapping_sub(u));
    let power = if u < UNIT / 2 {
        nearest(log.wrapping_mul(UNIT), ROOT)
    } else {
        nearest(log.wrapping_mul(ROOT), UNIT)
    };
    exp_neg(power)
}

pub(super) struct Axis {
    sn: i64,
    dn: i64,
    reach: i64,
    weights: Vec<i64>,
    total: i128,
}

impl Axis {
    // Identity is a single tap. Only the measured range allocates weights.
    pub(super) fn new(source: i32, dest: i32) -> Option<Self> {
        let (sn, dn) = (i64::from(source), i64::from(dest));
        if sn <= 0 || dn < sn || dn > sn.wrapping_mul(32) {
            return None;
        }
        let reach = dn.wrapping_sub(1).checked_div(sn).unwrap_or_default();
        let weights: Vec<_> = (reach.wrapping_neg()..=reach).map(|k| {
            let num = k.unsigned_abs().wrapping_mul(sn.unsigned_abs()).wrapping_mul(UNIT);
            i64::try_from(kernel(nearest(num, dn.unsigned_abs()))).unwrap_or_default()
        }).collect();
        let total = i128::from(weights.iter().sum::<i64>()).wrapping_mul(i128::from(sn));
        Some(Self { sn, dn, reach, weights, total })
    }

    // At edge j the area before that edge within destination pixel p is
    // clamp(j * dn - p * sn, 0, sn) / sn. Round the cumulative share up
    // exactly. For 62 -> 355 at x=31 one boundary is just above 7489.
    fn cumulative(&self, x: i64, j: i64) -> i32 {
        if j >= self.sn {
            return 8192;
        }
        let start = x.wrapping_sub(self.reach);
        let end = j.wrapping_mul(self.dn);
        let area: i64 = self.weights.iter().enumerate().map(|(index, weight)| {
            let p = start.wrapping_add(i64::try_from(index).unwrap_or_default());
            end.wrapping_sub(p.wrapping_mul(self.sn)).clamp(0, self.sn).wrapping_mul(*weight)
        }).sum();
        let num = (i128::from(area) << 13).wrapping_add(self.total).wrapping_sub(1);
        i32::try_from(num.checked_div(self.total).unwrap_or_default()).unwrap_or_default()
    }

    pub(super) fn identity(&self) -> bool {
        self.sn == self.dn
    }

    pub(super) fn sample(&self, pos: i32, read: impl Fn(i32) -> i32) -> i32 {
        let mut sum = 4096i32;
        for (index, weight) in self.taps(pos) {
            sum = sum.wrapping_add(read(index).wrapping_mul(weight));
        }
        sum >> 13
    }

    fn taps(&self, pos: i32) -> impl Iterator<Item = (i32, i32)> + '_ {
        let x = i64::from(pos);
        let first = x.wrapping_sub(self.reach).max(0).wrapping_mul(self.sn).checked_div(self.dn).unwrap_or_default();
        let limit = x.wrapping_add(self.reach).wrapping_add(1).min(self.dn);
        let last = limit.wrapping_mul(self.sn).wrapping_sub(1).checked_div(self.dn).unwrap_or_default();
        let mut prev = 0;
        (first..=last).map(move |i| {
            let q = self.cumulative(x, i.wrapping_add(1));
            let w = q.wrapping_sub(prev);
            prev = q;
            (i32::try_from(i).unwrap_or_default(), w)
        })
    }
}

pub(in crate::model::gdi) fn mixed_taps(source: i32, dest: i32) -> Option<Vec<Vec<(i32, i64)>>> {
    let axis = Axis::new(source, dest)?;
    Some((0..dest).map(|x| axis.taps(x).map(|(i, w)| (i, i64::from(w))).collect()).collect())
}

#[cfg(test)]
mod tests {
    use super::Axis;

    #[test]
    fn cumulative_just_over_an_integer() {
        // The second cumulative share is 7489.000000035862...
        let axis = Axis::new(62, 355).unwrap();
        assert_eq!(axis.taps(31).collect::<Vec<_>>(), [(4, 695), (5, 6795), (6, 702)]);
    }
}
