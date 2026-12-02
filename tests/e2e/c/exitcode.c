#include <stdio.h>
int main(int argc, char **argv) { printf("argc=%d %s\n", argc, argv[0] ? "has0" : "none"); return 42; }
