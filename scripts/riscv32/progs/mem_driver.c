void hex(unsigned v);
int mem(int n);

int run(void) {
    static const int ns[] = { 0, 1, -1, 1000, 77777, -32768 };
    for (int i = 0; i < 6; i++) hex(mem(ns[i]));
    return 0;
}
