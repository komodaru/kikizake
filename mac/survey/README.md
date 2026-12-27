# What macOS' libm answers, against public ways to compute the same

math.c prints the answers of 35 functions for 14,000 arguments each (any bits, small and large
ranges, near 1), 490,000 lines in all; macOS 26 (Intel) ran it on 2026-12-27. The table counts
the arguments of each function where a candidate differs from macOS: glibc 2.39, openlibm 0.8.7,
and the x87 unit computing with 64 bits and rounding once more to a double.

| function | glibc | openlibm | x87 |
|---|---|---|---|
| exp10 | 20 | | 19 |
| acos | 865 | 910 | 866 |
| acosh | 281 | 281 | 820 |
| asin | 122 | 307 | 126 |
| asinh | 1106 | 1106 | 2272 |
| atan | 372 | 415 | 370 |
| atanh | 512 | 512 | 703 |
| cbrt | 7115 | 1609 | 1086 |
| cos | 2525 | 2515 | 2527 |
| cosh | 1179 | 1178 | 15 |
| erf | 3450 | 3469 | 3414 |
| erfc | 2728 | 2723 | 2688 |
| exp | 13 | 879 | 16 |
| exp2 | 21 | 20 | 22 |
| expm1 | 750 | 757 | 20 |
| j0 | 2330 | 2293 | 4032 |
| j1 | 2124 | 1816 | 4058 |
| log | 2 | 170 | 0 |
| log10 | 968 | 60 | 33 |
| log1p | 486 | 487 | 253 |
| log2 | 44 | 57 | 40 |
| sin | 2029 | 2062 | 2030 |
| sinh | 1779 | 1779 | 16 |
| tan | 5576 | 5513 | 5570 |
| tanh | 2111 | 1953 | 9 |
| tgamma | 2792 | 1138 | 1669 |
| y0 | 2929 | 2669 | 4369 |
| y1 | 1436 | 1276 | 3930 |
| atan2 | 479 | 2335 | 475 |
| hypot | 1546 | 686 | 1549 |
| pow | 7 | 270 | 4 |
| lgamma, lgamma_r | 2914 | 2914 | 4311 |
| jn | 2615 | 2615 | 8231 |
| yn | 3528 | 3528 | 5272 |

No candidate reproduces any function. `log` agrees with the x87 unit on all 14,000, but not on
arguments chosen to lie near the middle of two doubles: of 24 such arguments, macOS differs from
the x87 unit (FYL2X) on 11 and from the correctly rounded logarithm on 8.
