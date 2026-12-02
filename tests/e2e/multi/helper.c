int shared_counter = 100;
static int calls;
int helper_add(int a, int b) { calls++; return a * b + calls; }
double helper_scale(double x) { return x * shared_counter; }
const char *helper_name(void) { return calls ? "called" : "fresh"; }
