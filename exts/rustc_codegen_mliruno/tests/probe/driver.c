#include <stdio.h>
#include <stdlib.h>
unsigned long long probe(void);
void rust_eh_personality(void) {}
void probe_panic(void) { printf("PANIC\n"); exit(99); }
int main(void) { printf("%llu\n", probe()); return 0; }
