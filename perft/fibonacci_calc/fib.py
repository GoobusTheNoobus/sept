RUNS = 10000
N = 1000
MOD = 1000000007


def fib(n):
    a = 0
    b = 1

    for _ in range(n):
        temp = (a + b) % MOD
        a = b
        b = temp

    return a


checksum = 0

for _ in range(RUNS):
    checksum = (checksum + fib(N)) % MOD

print(checksum)
