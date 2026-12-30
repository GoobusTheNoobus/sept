const RUNS: i32 = 10_000;
const N: i32 = 1_000;
const MOD: i32 = 1_000_000_007;

fn fib(n: i32) -> i32 {
    let mut a = 0;
    let mut b = 1;

    for _ in 0..n {
        let temp = (a + b) % MOD;
        a = b;
        b = temp;
    }

    a
}

fn main() {
    let mut checksum = 0;

    for _ in 0..RUNS {
        checksum = (checksum + fib(N)) % MOD;
    }

    println!("{}", checksum);
}
