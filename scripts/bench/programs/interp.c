// A bytecode interpreter: a switch over opcodes, a stack in memory, indirect control flow.
#include <stdint.h>
#include <stdio.h>
enum { PUSH, ADD, SUB, MUL, DUP, SWAP, JNZ, DEC, POP, XOR, SHL, HALT };
static const int32_t prog[] = {
    PUSH, 0, PUSH, 15000000,      // acc, counter
    SWAP, DUP, PUSH, 7, MUL, PUSH, 13, ADD, XOR, DUP, PUSH, 3, SHL, ADD, PUSH, 1000003, SUB, SWAP,  // acc = f(acc)
    DEC, DUP, JNZ, 4, POP, HALT};
static int64_t run(const int32_t *code) {
    int64_t st[64]; int sp = 0, pc = 0;
    for (;;) {
        switch (code[pc++]) {
        case PUSH: st[sp++] = code[pc++]; break;
        case ADD: sp--; st[sp - 1] += st[sp]; break;
        case SUB: sp--; st[sp - 1] -= st[sp]; break;
        case MUL: sp--; st[sp - 1] *= st[sp]; break;
        case XOR: sp--; st[sp - 1] ^= st[sp]; break;
        case SHL: sp--; st[sp - 1] <<= st[sp]; break;
        case DUP: st[sp] = st[sp - 1]; sp++; break;
        case SWAP: { int64_t t = st[sp - 1]; st[sp - 1] = st[sp - 2]; st[sp - 2] = t; break; }
        case DEC: st[sp - 1]--; break;
        case POP: sp--; break;
        case JNZ: { int32_t to = code[pc++]; if (st[--sp]) pc = to; break; }
        case HALT: return st[sp - 1];
        }
    }
}
int main(void) { printf("%lld\n", (long long)run(prog)); return 0; }
