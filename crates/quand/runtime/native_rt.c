/* Native runtime helpers for Cranelift-generated code (AOT linking).
   Keep this file tiny and dependency-free (libc only). */
#include <stdio.h>
#include <stdlib.h>

void quand_print_int(long long x) {
    printf("%lld\n", x);
    fflush(stdout);
}

void quand_print_bool(int x) {
    printf("%s\n", x ? "true" : "false");
    fflush(stdout);
}

/* code: 11 = integer overflow, 12 = division by zero */
void quand_rt_error(int code) {
    fprintf(stderr, "quand runtime error %d\n", code);
    fflush(stderr);
    exit(1);
}
