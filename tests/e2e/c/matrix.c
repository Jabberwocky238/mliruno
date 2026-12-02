#include <stdio.h>
#define N 24
static double a[N][N], b[N][N], c[N][N];
int main(void) {
    for (int i = 0; i < N; i++) for (int j = 0; j < N; j++) { a[i][j] = (i * 7 + j) % 11 - 5; b[i][j] = (i + j * 3) % 13 - 6; }
    for (int i = 0; i < N; i++) for (int j = 0; j < N; j++) { double s = 0; for (int k = 0; k < N; k++) s += a[i][k] * b[k][j]; c[i][j] = s; }
    double t = 0;
    for (int i = 0; i < N; i++) t += c[i][i] - c[i][N - 1 - i];
    printf("%.1f %.1f %.1f\n", t, c[3][5], c[N - 1][0]);
    return 0;
}
