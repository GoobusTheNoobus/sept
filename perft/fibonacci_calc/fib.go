package main

import "fmt"

const (
    RUNS = 10000
    N    = 1000
    MOD  = 1000000007
)

func fib(n int) int {
    a, b := 0, 1

    for i := 0; i < n; i++ {
        temp := (a + b) % MOD
        a = b
        b = temp
    }

    return a
}

func main() {
    checksum := 0

    for i := 0; i < RUNS; i++ {
        checksum = (checksum + fib(N)) % MOD
    }

    fmt.Println(checksum)
}
