# 使用

mliruno 有三种用法：

- **命令行工具**——根包附带的 `uno-opt`、`uno-mc`、`uno-ld`、`uno-readelf`。只要合适，选项就照 `mlir-opt`、`llvm-mc`、`ld.lld`、`llvm-readelf`，
  方便并排对照。见[命令行工具](cli.md)。
- **作为库**——依赖 `mliruno` crate，自己驱动解析、pass 和输出。见[作为库使用](library.md)。
- **作为 rustc 后端**——用 mliruno 编译 Rust crate，见下。

## 构建

```sh
git clone <仓库地址> mliruno && cd mliruno
cargo build --release --features dialect-aarch64    # 库和四个工具，带一个架构
ls target/release/{uno-opt,uno-mc,uno-ld,uno-readelf}
```

架构方言缺省一个都不编：用 `--features dialect-x86,dialect-aarch64,dialect-riscv` 点名要的，或用 `--all-features` 全要；
没开特性，就没有那个架构的方言、pass 和 `--triple`。

要求：支持 edition 2024 的较新稳定版 Rust。`mlirformat` 有七千多个 op，构建很占内存；编整个 rustc 后端时峰值 26 GB。

测性能一律用 `--release`；生成的解析器在 debug 下慢得多，没有代表性。

## rustc 后端

需要 nightly Rust 和 `rustc-dev` 组件（目录里的 `rust-toolchain.toml` 会要求安装）。

```sh
cd exts/rustc_codegen_mliruno && cargo build --release
rustc +nightly -Zcodegen-backend=target/release/librustc_codegen_mliruno.dylib \
    --target aarch64-unknown-linux-gnu -O --emit=obj --crate-type=lib foo.rs     # Linux 上是 .so
```

主力目标是 aarch64 Linux；riscv 能用；x86-64 上还有一些常见 crate 编不过。panic 展开缺省关着（`MLIRUNO_UNWIND=1` 打开），
所以 panic 会直接中止程序。
