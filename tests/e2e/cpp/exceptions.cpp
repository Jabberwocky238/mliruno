#include <cstdio>
#include <stdexcept>
#include <string>
struct Guard { int *c; ~Guard() { ++*c; } };
static int depth3(int x, int *dtors) { Guard g{dtors}; if (x > 1) throw std::runtime_error("deep " + std::to_string(x)); return x; }
static int depth2(int x, int *dtors) { Guard g{dtors}; return depth3(x + 1, dtors) * 2; }
static int depth1(int x, int *dtors) { Guard g{dtors}; try { return depth2(x + 1, dtors); } catch (const std::logic_error &) { return -1; } }
int main() {
    int dtors = 0, caught = 0;
    for (int i = 0; i < 3; i++) {
        try { std::printf("ok %d\n", depth1(i - 2, &dtors)); }
        catch (const std::exception &e) { caught++; std::printf("caught %s\n", e.what()); }
    }
    try { throw 42; } catch (int v) { caught += v; }
    std::printf("%d %d\n", caught, dtors);
    return 0;
}
