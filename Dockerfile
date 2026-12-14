FROM rust:1.90.0-slim-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-pc-windows-gnu
WORKDIR /build
COPY . .
RUN cargo test --locked --release \
    && cargo build --locked --release --target x86_64-pc-windows-gnu \
    && mkdir /out \
    && cp target/x86_64-pc-windows-gnu/release/matrix-rain.exe /out/Matrix.scr \
    && cd /out && sha256sum Matrix.scr > Matrix.scr.sha256

FROM scratch AS artifact
COPY --from=builder /out/ /
