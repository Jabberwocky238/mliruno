void hex(unsigned v);
void hexd(double d);
long long w(long long, long long, int);
int wcmp(long long, long long);
long long wdiv(long long, long long, double);
long long wmem(long long, double, int);

static void h64(long long v) { hex((unsigned)((unsigned long long)v >> 32)); hex((unsigned)v); }

int run(void) {
    static const long long vs[] = { 0, 1, -1, 7, -123456789012LL, 0x7fffffffffffffffLL, (long long)0x8000000000000000ULL,
                                    0xffffffffLL, 0x100000000LL, 0x123456789abcdefLL, -2, 1000000007LL };
    static const double xs[] = { 0.0, -3.75, 1e12, -9.5e17 };
    for (int i = 0; i < 12; i++)
        for (int j = 0; j < 12; j++) {
            h64(w(vs[i], vs[j], i * 7 + j * 3));
            hex(wcmp(vs[i], vs[j]));
            h64(wdiv(vs[i], vs[j], xs[(i + j) & 3]));
        }
    for (int i = 0; i < 12; i++)
        h64(wmem(vs[i], xs[i & 3], i & 3));
    return 0;
}
