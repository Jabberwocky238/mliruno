# 版本与发布

## 依赖写版本号，不写路径

为了让各 crate 各自迭代，crate 之间依赖 crates.io 上**发布的**版本，并钉死精确版本：

```toml
# crates/mlirpass/Cargo.toml
mlirformat = { version = "=0.13.5", default-features = false, features = ["all-dialects"] }
```

- 精确版本（`=x.y.z`）：下游用哪个版本由下游决定；上游发布新版本不会改变下游，直到下游升级。
- 本仓库的 crate 之间不写 `path = "../x"`，也不写 `workspace = true`。
- 例外：一个 crate 和它自己的宏子 crate（`mlirformat` ↔ `mlirformat-macros`）一起发布，用 `path` 加精确版本。
- 改了一个 crate 的对外接口，先发布新版本；下游升级到它是一次单独的修改，在那次修改里适配。

## 只前进第三位

在当前计划内，每个 crate 只前进版本号的第三位：

| crate | 范围 |
|---|---|
| mliruno（根包） | 0.1.x |
| moremath / moremath-macros | 0.2.x |
| mlircontext | 0.1.x |
| mlirformat / mlirformat-macros | 0.13.x |
| mlirpass | 0.16.x |
| mlirpass-macros | 0.6.x |
| mlirllvm | 0.1.x |
| mlirtarget | 0.1.x |

这些修改大多不兼容，正因如此下游要钉死精确版本。

## 宏子 crate

每个主包有自己的宏子 crate（`foo` ↔ `foo-macros`），由主包重导出。使用方只依赖、只引用主包（`mlirformat::mlir::op`、
`moremath::bit!`）；除主包外，没有哪个 `Cargo.toml` 列出 `*-macros`，宏生成的代码里也写主包的路径。
