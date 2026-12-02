# The cross environment the acceptance gates link and run ELF programs in: native aarch64, and
# x86-64 / i686 / MIPS32 (o32, LE) / MIPS64 (n64, LE) / RV32 under qemu-user. Built for linux/arm64.
FROM debian:bookworm
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates make python3 file binutils \
        clang lld llvm \
        gcc g++ \
        gcc-x86-64-linux-gnu g++-x86-64-linux-gnu \
        gcc-i686-linux-gnu g++-i686-linux-gnu \
        gcc-mipsel-linux-gnu g++-mipsel-linux-gnu \
        gcc-mips64el-linux-gnuabi64 g++-mips64el-linux-gnuabi64 \
        picolibc-riscv64-unknown-elf gcc-riscv64-unknown-elf \
        mingw-w64 \
        qemu-user \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /work
