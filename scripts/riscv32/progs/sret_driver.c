void hex(unsigned v);
struct S { int a; long long b; double c; int d[2]; };
struct S mk(int, long long, double);
long long use_mk(int, long long);
long long vsum2(int n, ...);

struct S mk_c(int a, long long b) {
    struct S s = { a * 3, b - a, (double)a * 1.5, { a, a + 11 } };
    return s;
}

static void h64(long long v) { hex((unsigned)((unsigned long long)v >> 32)); hex((unsigned)v); }

int run(void) {
    static const double cs[] = { 0.5, -2.25, 1e9 };
    for (int i = 0; i < 3; i++) {
        struct S s = mk(i * 5 - 3, 0x1234567890LL * (i + 1), cs[i]);
        hex(s.a); h64(s.b); h64((long long)(s.c * 4)); hex(s.d[0]); hex(s.d[1]);
        h64(use_mk(i * 9 - 4, -0x987654321LL * (i + 2)));
        // 变参从 a1 起；i64 / f64 放对齐的一对（a2/a3、a4/a5），最后一个在 a6
        h64(vsum2(i, 40 + i, 0x55555555aaLL * (i + 1), cs[i], -7 * i));
    }
    return 0;
}
