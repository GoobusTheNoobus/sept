const RUNS = 10000;
const N = 1000;
const MOD = 1000000007;

function fib(n) {
  let a = 0;
  let b = 1;

  for (let i = 0; i < n; i++) {
    const temp = (a + b) % MOD;
    a = b;
    b = temp;
  }

  return a;
}

let checksum = 0;

for (let i = 0; i < RUNS; i++) {
  checksum = (checksum + fib(N)) % MOD;
}

console.log(checksum);
