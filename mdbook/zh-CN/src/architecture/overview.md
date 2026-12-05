# 总览

## crate

| crate | 职责 | 对应上游 |
|---|---|---|
| `moremath` | 标准库之外的数（bf16、f16、tf32、u1/u4/i4），以及运行任务的 `Executor` | `APInt`/`APFloat` 的支撑、线程池 |
| `mlircontext` | 唯一的一份 IR `SSA<'a, O>`（带 use-def）；op 集合要满足的 `Op`、`Registry`、`Contains<T>` | `mlir/IR`、`MLIRContext` |
| `mlirformat` | 读文本（parse）、写文本（print）、判断 IR 是否合法（verify）；全部上游方言的 op；`#[mlir::op]`、`#[mlir::dialect]`、`#[mlir::registry]` 宏 | `AsmParser`、`AsmPrinter`、`Dialect/*/IR`、ODS |
| `mlirpass` | 变换 IR：pass 管理器、模式改写、方言转换、分析、fold 与 canonicalize、上游不涉及 LLVM 的变换和下降 | `mlir/Pass`、`mlir/Transforms`、`Conversion`、`Dialect/*/Transforms` |
| `mlirtarget` | 单向导出：LLVM IR 文本、SPIR-V 二进制、GLSL 源码、GPU 机器码与镜像 | `mlir/Target`、`mlir-translate` |
| `mlirllvm` | 用 Rust 写的 LLVM：读写 `.ll`、intrinsic、`-O0`..`-O3`、CPU 机器码与目标文件 | `opt`、`llc -filetype=obj` |
| `mliruno`（根包） | 把各 crate 收在一个名字下；`mliruno` 二进制（`opt`、`translate`）；跨 crate 的集成测试 | `mlir-opt`、`mlir-translate` |

## 依赖方向

```text
moremath ← mlircontext ← mlirformat ← mlirpass
                      ↖──────────── mlirtarget（读 SSA 导出）
mlirllvm：独立（只依赖 moremath）
```

- mlircontext 只依赖 moremath 和第三方 crate，不依赖 mlirformat。
- mlirllvm 完全不依赖 MLIR。工作区其余部分通过 `.ll` 文本与它衔接：mlirtarget 把 llvm 方言写成 `.ll`，
  mlirllvm 读入。
- crate 之间依赖发布的精确版本（`=x.y.z`），不用 `path` 或 workspace（见[版本与发布](../dev/versioning.md)）。

## 一个模块的一生

```text
            mlirformat::parse::<O>            mlirpass::PassManager            mlirtarget
 MLIR 文本 ──────────────────────► SSA<O> ─────────────────────────► SSA<O> ─────────────► .ll / .spv / GLSL / GPU 代码
                                     │                                  │
                         mlirformat::verify                  mlirformat::print ──► MLIR 文本
                                                                                        .ll ──► mlirllvm ──► .o
```

1. **解析**：`mlirformat::parse::<O>(src)` 直接从文本建 `SSA<O>`。`O` 是 op 集合，名字不在其中的 op 是解析错误。
2. **校验**：`mlirformat::verify(&ssa)` 检查 ODS 约束、trait 和各方言的规则。
3. **变换**：mlirpass 在 `SSA` 上跑 pass 管线，每个 pass 对 `O` 泛型，约束写明它需要什么（`O: Contains<T>`、interface）。
4. **打印或导出**：`mlirformat::print` 写回文本，mlirtarget 写出其他格式。

从头到尾只有**一份** IR：解析器、pass、导出器之间没有 IR 的相互转换。
