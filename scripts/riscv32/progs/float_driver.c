void hex(unsigned v);
void hexd(double d);
void hexf(float f);
double fd(double, double, int);
float fs(float, float);
int toint(double, float);

int run(void) {
    static const double ds[] = { 0.0, -0.0, 1.5, -2.25, 1e10, -3e-5, 123456.789, 0.1 };
    static const float fls[] = { 0.0f, 1.0f, -7.5f, 3.25f, 1e4f, -0.001f };
    for (int i = 0; i < 8; i++)
        for (int j = 0; j < 8; j++) hexd(fd(ds[i], ds[j], i * 13 - 40));
    for (int i = 0; i < 6; i++)
        for (int j = 0; j < 6; j++) hexf(fs(fls[i], fls[j]));
    for (int i = 0; i < 8; i++)
        for (int j = 0; j < 6; j++) hex(toint(ds[i] / 1e5, fls[j] < 0 ? -fls[j] : fls[j]));
    return 0;
}
