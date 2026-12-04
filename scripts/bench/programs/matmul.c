// Dense matrix multiply, doubles: loads, stores, fused multiply-add chains.
#include <stdio.h>
#define N 200
static double a[N][N], b[N][N], c[N][N];
int main(void) {
    for (int i = 0; i < N; i++)
        for (int j = 0; j < N; j++) {
            a[i][j] = (double)((i * 7 + j * 3) % 17) / 8.0;
            b[i][j] = (double)((i * 5 + j * 11) % 13) / 4.0;
        }
    for (int r = 0; r < 20; r++)
        for (int i = 0; i < N; i++)
            for (int j = 0; j < N; j++) {
                double s = 0;
                for (int k = 0; k < N; k++) s += a[i][k] * b[k][j];
                c[i][j] = s + c[i][j] * 0.5;
            }
    double t = 0;
    for (int i = 0; i < N; i++) t += c[i][i] + c[i][N - 1 - i];
    printf("%.6f\n", t);
    return 0;
}
