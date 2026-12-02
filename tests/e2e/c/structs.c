#include <stdio.h>
struct small { int a, b; };
struct pair { double x, y; };
struct big { long v[6]; char tag; };
struct mixed { char c; int i; float f; short s; };
static struct small mk(int a) { struct small s = {a, a * 2}; return s; }
static struct pair add(struct pair p, struct pair q) { struct pair r = {p.x + q.x, p.y + q.y}; return r; }
static struct big grow(struct big b) { for (int i = 0; i < 6; i++) b.v[i] *= 3; b.tag++; return b; }
static int sum_mixed(struct mixed m) { return m.c + m.i + (int)m.f + m.s; }
int main(void) {
    struct small s = mk(21);
    struct pair p = add((struct pair){1.5, 2.5}, (struct pair){0.25, -1});
    struct big b = {{1, 2, 3, 4, 5, 6}, 'A'};
    b = grow(b);
    struct mixed m = {'x', 1000, 2.75f, -3};
    printf("%d %d %.2f %.2f %ld %ld %c %d\n", s.a, s.b, p.x, p.y, b.v[0], b.v[5], b.tag, sum_mixed(m));
    return 0;
}
