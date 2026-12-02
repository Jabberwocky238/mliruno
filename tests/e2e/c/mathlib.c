#include <stdio.h>
#include <math.h>
int main(void) {
    printf("%.6f %.6f %.6f %.6f\n", sin(1.0), cos(1.0), exp(1.0), log(10.0));
    printf("%.6f %.6f %.6f\n", pow(2.0, 0.5), atan2(1.0, -1.0), (double)sinf(0.5f));
    return 0;
}
