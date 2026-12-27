/* Prints what the system's math functions answer for a fixed list of arguments. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern double __exp10(double);
extern double lgamma_r(double, int *);

static uint64_t state = 0x9E3779B97F4A7C15ull;
static uint64_t next(void) {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    return state;
}
static double from(uint64_t bits) { double x; memcpy(&x, &bits, 8); return x; }
static uint64_t of(double x) { uint64_t bits; memcpy(&bits, &x, 8); return bits; }

/* 0: any bits; 1: [-1,1); 2: [-20,20); 3: [-800,800); 4: tiny exponents; 5: near 1; 6: large */
static double argument(int kind) {
    uint64_t r = next();
    double unit = (double)(next() >> 11) * 0x1p-53;
    switch (kind) {
    case 0: return from(r);
    case 1: return unit * 2 - 1;
    case 2: return unit * 40 - 20;
    case 3: return unit * 1600 - 800;
    case 4: return from((r & 0x800FFFFFFFFFFFFFull) | ((uint64_t)(1023 - next() % 70) << 52));
    case 5: return 1 + (unit - 0.5) * 0x1p-3;
    default: return from((r & 0x800FFFFFFFFFFFFFull) | ((uint64_t)(1023 + next() % 80) << 52));
    }
}

#define EACH 2000
int main(void) {
    static const struct { const char *name; double (*f)(double); } one[] = {
        {"exp10", __exp10}, {"acos", acos}, {"acosh", acosh}, {"asin", asin}, {"asinh", asinh}, {"atan", atan},
        {"atanh", atanh}, {"cbrt", cbrt}, {"cos", cos}, {"cosh", cosh}, {"erf", erf}, {"erfc", erfc}, {"exp", exp},
        {"exp2", exp2}, {"expm1", expm1}, {"j0", j0}, {"j1", j1}, {"log", log}, {"log10", log10}, {"log1p", log1p},
        {"log2", log2}, {"sin", sin}, {"sinh", sinh}, {"tan", tan}, {"tanh", tanh}, {"tgamma", tgamma}, {"y0", y0},
        {"y1", y1},
    };
    static const struct { const char *name; double (*f)(double, double); } two[] = {
        {"atan2", atan2}, {"hypot", hypot}, {"pow", pow},
    };
    for (size_t i = 0; i < sizeof one / sizeof *one; i++) {
        double (*volatile f)(double) = one[i].f;
        for (int kind = 0; kind < 7; kind++)
            for (int n = 0; n < EACH; n++) {
                double x = argument(kind);
                printf("%s %016llx %016llx\n", one[i].name, of(x), of(f(x)));
            }
    }
    for (size_t i = 0; i < sizeof two / sizeof *two; i++) {
        double (*volatile f)(double, double) = two[i].f;
        for (int kind = 0; kind < 7; kind++)
            for (int n = 0; n < EACH; n++) {
                double x = argument(kind), y = argument(kind);
                printf("%s %016llx %016llx %016llx\n", two[i].name, of(x), of(y), of(f(x, y)));
            }
    }
    for (int kind = 0; kind < 7; kind++)
        for (int n = 0; n < EACH; n++) {
            double x = argument(kind);
            int order = (int)(next() % 25) - 4, sign = 0;
            double (*volatile gamma)(double) = lgamma;
            double (*volatile with)(double, int *) = lgamma_r;
            double (*volatile bj)(int, double) = jn;
            double (*volatile by)(int, double) = yn;
            double plain = gamma(x);
            int global = signgam;
            double reentrant = with(x, &sign);
            printf("lgamma %016llx %016llx %d\n", of(x), of(plain), global);
            printf("lgamma_r %016llx %016llx %d\n", of(x), of(reentrant), sign);
            printf("jn %d %016llx %016llx\n", order, of(x), of(bj(order, x)));
            printf("yn %d %016llx %016llx\n", order, of(x), of(by(order, x)));
        }
    return 0;
}
