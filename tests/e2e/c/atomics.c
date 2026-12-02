#include <stdio.h>
#include <stdatomic.h>
static _Atomic long counter = 0;
static _Atomic int flag = 0;
int main(void) {
    for (int i = 0; i < 1000; i++) atomic_fetch_add(&counter, i);
    long expected = 499500;
    int ok = atomic_compare_exchange_strong(&counter, &expected, 1);
    int old = atomic_exchange(&flag, 7);
    atomic_thread_fence(memory_order_seq_cst);
    atomic_fetch_sub_explicit(&counter, 1, memory_order_relaxed);
    atomic_fetch_or(&flag, 8);
    atomic_fetch_and(&flag, 13);
    printf("%d %ld %d %d\n", ok, atomic_load(&counter), old, atomic_load(&flag));
    return 0;
}
