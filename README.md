# sept
Sept is a WIP programming language. Solved my programming language crisis! 
It is VERY early in development. Do not expect it to resemble anything like a language!

## What is it
A programming language that is inspired by my style - what I want from my programming language.
Obviously, it's not gonna be even close to production languages, but its still pretty cool. Its
me trying to solve a problem but not having the best success - at least I tried 😅

## What it isn't
A production ready programming language that is safe for big codebases.

## How to run
It is in Rust, so Cargo is needed. Git is also needed (for cloning).

Cloning:
```bash
git clone https://github.com/GoobusTheNoobus/sept
cd sept/septc
```

Building:
```bash
cargo build --release
```

Running:
```bash
./target/release/septc
```

## How to use
Right now, SeptC(ompiler) doesn't support compiling from a source file, only REPL
is supported. Launching the executable will bring you there.

## My ambitions
I hope to make Sept self-hosted someday, with it compiling bytecode targetting a 
Virtual Machine that I will implement in Rust. 

