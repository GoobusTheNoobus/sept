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
| Zig | 21.0 ms |
| Rust | 22.9 ms |
| C | 23.4 ms |
|Sept | 23.9 ms |  
| Go | 32.6 ms | 
| Node.js | 90.9 ms |
| Python | 701.8 ms |


