# 建立扩展 crate

扩展是 mliruno workspace **之外**的普通 Cargo 项目，依赖 crates.io 上的发布版本。

```toml
[package]
name = "my-extension"
version = "0.1.0"
edition = "2021"

[dependencies]
mliruno = { version = "=0.1.1", default-features = false, features = ["std", "dialect.llvm"] }
mlircontext = "=0.1.7"
moremath = { version = "=0.2.3", features = ["std"] }

# 不属于任何外层 workspace
[workspace]
```

- **钉死精确版本**（`=x.y.z`）。mliruno 的各 crate 用第三位前进不兼容的修改；由你显式升级，在那次修改里适配。
- **每个只有一份。** 你的 crate、mlirformat、mlirpass 必须用同一份 mlircontext 和 mlirformat，因为 `SSA<O>` 在它们之间
  直接在内存里传递。版本取 mliruno 发布的 manifest 里用的。
- **feature 选择上游。** `dialect.<name>` 打开一个上游方言（以及它依赖的方言）；`target.<cpu>` 打开 mlirllvm 的一个 CPU
  后端。只开程序需要的：没打开的方言不在 `#[mlirformat::mlir::upstream]` 的注册表里，它的 pass 也不编译。
- **宏经主包。** 写 `mlirformat::mlir::op`（或 `mliruno::format::mlir::op`），自己不要依赖 `mlirformat-macros`。

> **进行中**：已发布的 `mliruno` 0.1.0 仍是旧架构；这里介绍的扩展 API 随下一批发布的版本提供（mliruno 0.1.1、
> mlirpass 0.16.1、mlirllvm 0.1.1）。mlircontext 0.1.7 与 mlirformat 0.13.5 已经发布。

## 目录

一个便于扩大的布局，仿照 mliruno 自己的（一个 op 一个文件，一个方言一个目录）：

```text
my-extension/
├── Cargo.toml          # 自己的 [workspace]
├── src/
│   ├── main.rs         # 驱动程序
│   ├── registry.rs     # #[mlir::registry] enum Ops
│   ├── dialect/        # mod.rs：#[mlir::dialect]；一个 op 一个文件
│   ├── rewrites/       # DialectRewrites、fold、canonicalization pattern
│   ├── passes/         # 一个 pass 一个文件
│   └── backend/        # mlirllvm Plugin：intrinsic、LLVM pass
└── tests/              # 期望输出来自参照工具，绝不来自自己
```
