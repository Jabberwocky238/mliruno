#include <stdio.h>
extern int shared_counter;
int helper_add(int, int);
double helper_scale(double);
const char *helper_name(void);
int main(void) {
    shared_counter += helper_add(3, 4);
    printf("%d %.2f %s\n", shared_counter, helper_scale(2.5), helper_name());
    return 0;
}
