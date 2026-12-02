#include <stdio.h>
static _Thread_local int tv = 3;
static _Thread_local long arr[4] = {1, 2, 3, 4};
int main(void) {
    tv *= 7; arr[2] += tv;
    printf("%d %ld\n", tv, arr[2]);
    return 0;
}
