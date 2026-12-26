# Performance Tests

This folder contains performance tests for different languages of the same
program. They are measured by Hyperfine.

## Languages

* Python - `python`
* JS - `node`
* Go - `go`
* C - `clang`
* Rust - `rustc`
* Zig - `zig`
* The one and only Sept - `septc`

## Requirements

You must have `septc`, along with compilers of the other languages installed to
your path.

## Results

| Language | Naive Fibonacci (n=35, 100 runs) | 
| --- | --- |
| Zig | 21.0 ms	|
Rust	22.9 ms	1.04× faster
C	23.4 ms	1.02× faster
Sept	23.9 ms	Baseline
Go	32.6 ms	1.36× slower
Node.js	90.9 ms	3.80× slower
Python	701.8 ms	29.36× slower
