#include <stdint.h>
#include <stdio.h>

int32_t fibonacci(int32_t n) {
  if (n <= 1) {
    return n;
  }

  return fibonacci(n - 1) + fibonacci(n - 2);
}

int main(void) {
  printf("%d\n", fibonacci(35));
  return 0;
}
