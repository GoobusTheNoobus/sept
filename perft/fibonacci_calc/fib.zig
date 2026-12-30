const std = @import("std");

const RUNS: i32 = 10_000;
const N: i32 = 1_000;
const MOD: i32 = 1_000_000_007;

fn fib(n: i32) i32 {
    var a: i32 = 0;
    var b: i32 = 1;

    var i: i32 = 0;
    while (i < n) : (i += 1) {
        const temp = @mod(a + b, MOD);
        a = b;
        b = temp;
    }

    return a;
}

pub fn main() void {
    var checksum: i32 = 0;

    var i: i32 = 0;
    while (i < RUNS) : (i += 1) {
        checksum = @mod(checksum + fib(N), MOD);
    }

    std.debug.print("{d}\n", .{checksum});
}
