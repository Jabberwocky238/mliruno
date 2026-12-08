void hex(unsigned v);
void hexd(double d);
double mix(int, double, long long, float, int, double, long long, float, int, double, long long, float, double, double, double, double, double, long long);
double call_mix(int, double);
long long ret64(long long, float);

double ext_mix(int a, double x, long long p, float s, int b, double y, long long q, float t, int c, double z, long long r, float u,
               double w0, double w1, double w2, double w3, double w4, long long last) {
    return a * 1.0 + x * 2.0 + (double)p + s + b * 3.0 - y + (double)q * t + c + z * 0.5 + (double)(r >> 20) + u + w0 - w1 + w2 * w3 + w4 + (double)(last & 0xffff);
}

int run(void) {
    static const double xs[] = { 0.0, -1.5, 3.25, 1e6 };
    for (int i = 0; i < 4; i++) {
        hexd(mix(i, xs[i], 1000000007LL * i, 0.5f * i, -i, xs[3 - i], -3LL * i, 1.25f, 7 * i, xs[i] * 2, 0x123456789LL, -2.5f,
                 1.0, 2.0, xs[i], 4.0, 5.0, 0x7fffffff12345678LL - i));
        hexd(call_mix(i * 5 - 3, xs[i]));
        long long v = ret64(0x100000000LL * i - 5, 2.75f * i);
        hex((unsigned)((unsigned long long)v >> 32)); hex((unsigned)v);
    }
    return 0;
}
