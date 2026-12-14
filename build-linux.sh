#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p target/native dist
rustc --edition=2021 --crate-type staticlib -C panic=abort -O -A dead_code src/main.rs -o target/native/librain.a
cc -std=c11 -O2 -Wall -Wextra native/linux/matrix.c target/native/librain.a -lX11 -ldl -lpthread -lm -o dist/matrix-rain
echo "Built dist/matrix-rain"
