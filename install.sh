#!/bin/sh
# build and install sept compiler for Linux and MacOS

set -euo pipefail

echo ">>> building septc"
cargo build --release

echo ">>> installing septc"
sudo mkdir -p /usr/local/bin
sudo install -m 755 target/release/septc /usr/local/bin/septc

echo ">>> done! try it by running septc"
