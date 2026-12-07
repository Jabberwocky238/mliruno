# 使用

mliruno 有两种用法：

- **命令行工具**——根包附带的 `uno-opt`、`uno-mc`、`uno-readelf`。只要合适，选项就照 `mlir-opt`、`llvm-mc`、`llvm-readelf`，
  方便并排对照。见[命令行工具](cli.md)。
- **作为库**——依赖 `mliruno` crate，自己驱动解析、pass 和输出。见[作为库使用](library.md)。

## 构建

```sh
git clone <仓库地址> mliruno && cd mliruno
cargo build --release            # 构建库和三个工具
ls target/release/{uno-opt,uno-mc,uno-readelf}
```

要求：支持 edition 2024 的较新稳定版 Rust。仓库只用 `std`，不支持 `no_std`。运行时不读任何环境变量。

测性能一律用 `--release`；生成的解析器在 debug 下慢得多，没有代表性。
