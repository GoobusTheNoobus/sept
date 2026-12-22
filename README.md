# sept

*A programming language built from the ground up, without the use of any
AI-generated code.*

Sept (meaning 'seven' in French) is a hobby programming language written
in Rust. It is heavily work in progress - syntax, design choices, and
compilation are subject to changes.

## What is it

A programming language that is inspired by my style - what I want from my
programming language. Obviously, it's not gonna be even close to production
languages, but its still pretty cool. Its me trying to solve a problem but
not having the best success - at least I tried 😅

## What it isn't

A production ready programming language that is safe for big codebases.

## Examples

```sept
var x = 10;
con y = 20;

x = x + y;
log x;
```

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

* `septc` - brings you to an interactive REPL shell
* `septc <code.sept>` - executes the code inside code.sept

## My ambitions

I hope to make Sept self-hosted someday, with it compiling bytecode targeting a
Virtual Machine that I will implement in Rust.

## Testing

Previously, all test suites were written by AI. However, I removed them and
intend to write them by hand, just like the rest of the project.

## License

Licensed under the MIT license.
