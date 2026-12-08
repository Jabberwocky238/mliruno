void hex(unsigned v);
int ops(int a, int b);
int loop(int n);
int many(int, int, int, int, int, int, int, int, int, int);

int run(void) {
    static const int vs[] = { 0, 1, -1, 7, -7, 100, -12345, 0x7fffffff, (int)0x80000000, 255, 65535, 3 };
    for (int i = 0; i < 12; i++)
        for (int j = 0; j < 12; j++)
            if (vs[j] != 0) hex(ops(vs[i], vs[j]));
    hex(loop(10));
    hex(loop(33));
    for (int a = 0; a < 7; a++) hex(many(a, 2, 3, 4, 5, 6, 7, 8, 9, 10 + a));
    return 0;
}
