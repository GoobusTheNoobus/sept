# Sept

<img width="1533" height="898" alt="image" src="https://github.com/user-attachments/assets/0d78b0fb-bdc0-4f4e-a582-2471201080b9" />

> *"an idiot admires complexity, a genius admires simplicity" - Terry A. Davis*

Sept is a fast, compiled, hobby programming language implemented in Rust, and
aimed at LLVM-based native compilation.

[Performance](./perft/)

## What is it

An experimental programming language written for fun, showing
**you don't have to resort to Vibe Coding to create a cool project from scratch**.

## What it isn't

A production ready programming language that is safe for big codebases.

## How to run

It is in Rust, so Cargo is needed. Git is also needed (for cloning).
You will also need LLVM and Clang installed on your system, which I will not
provide instructions for since it is different on every operating system. You can check
using

```
llvm-config --version
clang --version

```

Cloning:

```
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

## How to install

Linux/MacOS:

```bash
./install.sh
```

Windihs:

```pwsh
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

## Usage

```
sept [OPTIONS...] <file_to_compile.sept>
```

Command line interface:

| Option | Description |
| --- | --- |
| `-h`, `--help` | Print usage and option information |
| `-v`, `--version` | Print the compiler version |
| `--ast` | Parse the file and print its abstract syntax tree |
| `--ir` | Generate and print LLVM intermediate representation |
| `--optimize` | Reserved for optimized compilation |

> [!NOTE]
> Combining shorthand options (like combining `-h` and `-v` into `-hv`) is **not** supported.

## Made by

[GoobusTheNoobus](https://github.com/GoobusTheNoobus/) (David H). AI was partially used to catch
certain bugs in Code Generation, since I wasn't too familiar with LLVM. Frontend was all coded
myself.

## License

Licensed under the MIT license.
