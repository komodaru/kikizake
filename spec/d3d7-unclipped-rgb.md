# Direct3D 7 unclipped RGB and MMX span bounds

This argument connects the edge setup and accumulator laws in
`src/model/d3dim.rs` to the span and pitched-address laws for
`D3D7.TRI.CLIP`. It applies to the executor's sixteenth-pixel LONG
coordinates and targets from 1 through 256 pixels on each axis.

## Edge interpolation

Let `(xa, ya)` and `(xb, yb)` be the endpoints in increasing Y order,
and let `first` and `row` be the first and current active rows of
that edge. The walk uses `max(ICEIL(ya), 0)` and
`min(ICEIL(yb), height)` as its inclusive and exclusive ends. This holds
for the long edge, the upper short edge, and the lower short edge whenever
the corresponding rows exist. The active-row Kani law gives
`ya <= first <= row <= yb`. An active edge has distinct heights because
equal heights have equal ICEIL results. Thus `H = yb - ya >= 1/16`.
Write `F = first - ya` and `n = row - first`. Then
`0 <= F + n <= H` and `0 <= n <= 255`.

The vertex-column Kani law bounds the endpoints to `[-15/16, U]`,
where `U = 1` for width one and `U = width - 1/16` otherwise. The
subtraction `dx = xb - xa` is exact in binary32 because the endpoints
are multiples of 1/16 within that interval. Its magnitude is at most
`256 + 15/16`.

Use `u = 2^-24`, the binary32 relative error bound for round-to-nearest
on normal results. The rounded height `Q` is at least 1/16 and
`Q >= H(1 - u)`. The rounded first-row offset `O` is nonnegative and
`O <= F(1 + u)`. Both exact differences are zero or normal. The
nonzero quotient `dx/Q` is normal in binary32. The short slope uses one
binary32 rounding and the long slope one binary64 rounding followed by
chopping to binary32. Both preserve the sign and satisfy
`|slope| <= (1 + 2^-22)|dx|/Q`, including the zero case. In particular,
`|slope| < 257*16`.

Consequently `(O + n)*slope` has the sign of `dx` or is zero and
has magnitude at most `|dx|(1 + 2^-22)(1 + u)/(1 - u)`. The excess
over `|dx|` is less than `1/4096` even at `|dx| = 257`.
For the first row, the exact product `O*slope` is therefore smaller
than 258 in magnitude. The anchor evaluates this product and adds
`xa` using two binary32 roundings. Both operations are within
`[-1024, 1024]`, so their errors total at most `2*2^-14` pixels.
Writing `anchor` for the resulting float, the reference position
`anchor + n*slope` is within `1/64` pixel of the closed interval
between the two endpoint columns. This also bounds `anchor` itself.

## Accumulator and output columns

Decode an unbiased edge as its integer column plus its 31-bit fraction.
The anchor-phase Kani law bounds this phase relative to `anchor` by
`[-2^-20, 2 + 2^-20]`, or `[-2^-20, 1 + 2^-20]` for width one
where `anchor <= 1 + 1/64`. These bounds include the rounding of
the law's binary64 comparisons. The signed step law preserves the
fractional range and adds the same fixed-point increment each row.
When the fractional increment is zero, no carry occurs. The
slope-quantization law bounds the increment error by one fractional
unit, so over at most 255 steps the magnitude is less than `2^-23`.

Add these errors to the reference position. The result is strictly
greater than `-1` and strictly less than `width + 2` for each
width. Its integer column is therefore in `[-1, width + 1]`. On
row zero every active edge has `first = 0`, so the anchor column is
nonnegative by the anchor-phase law and `anchor > -1`.

The unclipped-span Kani law applies these column bounds in both
directions, including the right-to-left bias and exclusive end. The
emitted columns are in `[0, width]` on row zero and
`[-1, width]` on later rows. The pitched-address Kani law covers those
columns, including split stores. The Ramp input after side clipping
uses a different coordinate grid and its first-row condition remains open.
