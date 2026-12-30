#include <stdint.h>
#include <stdio.h>

#define RUNS 10000
#define N 1000
#define MOD 1000000007

int32_t fib(int32_t n) {
  int32_t a = 0;
  int32_t b = 1;

  for (int32_t i = 0; i < n; i++) {
    int32_t temp = (a + b) % MOD;
    a = b;
    b = temp;
  }

  return a;
}

int main(void) {
  int32_t checksum = 0;

  for (int32_t i = 0; i < RUNS; i++) {
    checksum = (checksum + fib(N)) % MOD;
  }

  printf("%d\n", checksum);
  return 0;
}
