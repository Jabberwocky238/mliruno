#include <stdio.h>
#include <math.h>
struct body { double x, y, z, vx, vy, vz, m; };
static struct body bs[3] = {{0, 0, 0, 0, 0, 0, 10}, {1, 0, 0, 0, 3, 0, 0.1}, {0, 2, 0, -2, 0, 0.5, 0.2}};
int main(void) {
    for (int step = 0; step < 200; step++) {
        for (int i = 0; i < 3; i++) for (int j = i + 1; j < 3; j++) {
            double dx = bs[i].x - bs[j].x, dy = bs[i].y - bs[j].y, dz = bs[i].z - bs[j].z;
            double d2 = dx * dx + dy * dy + dz * dz, mag = 0.001 / (d2 * sqrt(d2));
            bs[i].vx -= dx * bs[j].m * mag; bs[i].vy -= dy * bs[j].m * mag; bs[i].vz -= dz * bs[j].m * mag;
            bs[j].vx += dx * bs[i].m * mag; bs[j].vy += dy * bs[i].m * mag; bs[j].vz += dz * bs[i].m * mag;
        }
        for (int i = 0; i < 3; i++) { bs[i].x += 0.001 * bs[i].vx; bs[i].y += 0.001 * bs[i].vy; bs[i].z += 0.001 * bs[i].vz; }
    }
    printf("%.9f %.9f %.9f\n", bs[1].x, bs[1].y, bs[2].z);
    return 0;
}
