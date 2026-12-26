#!/bin/sh
set -e

clang -O2 fib.c -o fib_c
rustc -C opt-level=2 fib.rs -o fib_rs
go build -o fib_go fib.go
zig build-exe fib.zig -O ReleaseFast -femit-bin=fib_zig
septc fib.sept --optimize
clang fib.o -o fib_sept

hyperfine \
  --warmup 10 \
  --runs 100 \
  --min-benchmarking-time 10 \
  './fib_c' \
  './fib_rs' \
  './fib_go' \
  './fib_zig' \
  './fib_sept' \
  'python fib.py' \
  'node fib.js'
