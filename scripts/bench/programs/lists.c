// Pointer chasing: a linked list built from an array pool, reversed and summed; a binary tree.
#include <stdint.h>
#include <stdio.h>
#define N 200000
struct node { struct node *next; int64_t v; };
struct tree { struct tree *l, *r; int32_t k; };
static struct node pool[N];
static struct tree tpool[N];
static int tn;
static struct tree *insert(struct tree *t, int32_t k) {
    struct tree **at = &t;
    while (*at) at = k < (*at)->k ? &(*at)->l : &(*at)->r;
    struct tree *n = &tpool[tn++]; n->k = k; n->l = n->r = 0; *at = n;
    return t;
}
static int64_t depth_sum(struct tree *t, int d) { return t ? d + depth_sum(t->l, d + 1) + depth_sum(t->r, d + 1) : 0; }
int main(void) {
    struct node *head = 0;
    for (int i = 0; i < N; i++) { pool[i].v = i * 3 % 1001; pool[i].next = head; head = &pool[i]; }
    int64_t s = 0;
    for (int r = 0; r < 200; r++) {
        struct node *prev = 0, *cur = head;
        while (cur) { struct node *n = cur->next; cur->next = prev; prev = cur; cur = n; }
        head = prev;
        for (struct node *p = head; p; p = p->next) s += p->v ^ r;
    }
    struct tree *t = 0; uint32_t x = 1;
    for (int i = 0; i < N; i++) { x = x * 1664525u + 1013904223u; t = insert(t, (int32_t)(x >> 8)); }
    printf("%lld %lld\n", (long long)s, (long long)depth_sum(t, 0));
    return 0;
}
