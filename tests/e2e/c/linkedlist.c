#include <stdio.h>
#include <stdlib.h>
struct node { int v; struct node *next; };
int main(void) {
    struct node *head = NULL;
    for (int i = 0; i < 100; i++) { struct node *n = malloc(sizeof *n); n->v = i * i % 97; n->next = head; head = n; }
    struct node *prev = NULL;
    while (head) { struct node *nx = head->next; head->next = prev; prev = head; head = nx; }
    long s = 0; int c = 0;
    for (struct node *n = prev; n; ) { s += (long)n->v * ++c; struct node *nx = n->next; free(n); n = nx; }
    printf("%ld %d\n", s, c);
    return 0;
}
