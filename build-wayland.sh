#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p target/native dist
rustc --edition=2021 --crate-type staticlib -C panic=abort -O -A dead_code src/main.rs -o target/native/librain.a
xml=native/linux/ext-idle-notify-v1.xml
wayland-scanner client-header "$xml" target/native/idle.h
wayland-scanner private-code "$xml" target/native/idle.c
cc -std=c11 -O2 -Wall -Wextra -Itarget/native native/linux/wayland.c target/native/idle.c \
    target/native/librain.a $(pkg-config --cflags --libs gtk+-3.0 wayland-client) \
    -ldl -lpthread -lm -o dist/matrix-rain-wayland
echo "Built dist/matrix-rain-wayland"
