# 命令行

根包的二进制 `mliruno`（`--features cli`）提供两个子命令，参数与上游 23.1.5 的工具一致：

| 子命令 | 对应 | 输入 → 输出 |
|---|---|---|
| `mliruno opt` | `mlir-opt` | MLIR 文本 → 跑 pass → MLIR 文本 |
| `mliruno translate` | `mlir-translate` 的导出 | MLIR 文本 → mlirtarget 的产物 |

`.ll` 到目标文件不在这里，而是 mlirllvm 自己的二进制 `mlirllvm`（见 [mlirllvm](crates/mlirllvm.md)）。

## `mliruno opt`

```sh
mliruno opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))' -o out.mlir
mliruno opt input.mlir --canonicalize --cse            # pass 标志的写法
mliruno opt - < input.mlir                             # 从标准输入读
mliruno opt input.mlir --mlir-disable-threading        # 单线程
```

- 默认开线程（与 `mlir-opt` 一样），所有工作共用一个 `moremath::ThreadMulti` 线程池；
  `--mlir-disable-threading` 时只用一个线程。输出与线程数无关。
- `--pass-pipeline` 是唯一一处按名字在运行时选择的地方：pass 名字在编译进来的 pass 集合里查找。

## `mliruno translate`

```sh
mliruno translate --mlir-to-llvmir   input.mlir -o out.ll     # llvm 方言 → LLVM IR 文本
mliruno translate --serialize-spirv  input.mlir -o out.spv    # spirv 方言 → SPIR-V 二进制
mliruno translate --spirv-to-glsl    input.mlir -o out.comp   # spirv 方言 → GLSL 源码
```

`translate` 不跑任何 pass：输入应当已经降级到对应方言（先用 `mliruno opt` 降级）。

## 一条完整的路径

```sh
mliruno opt prog.mlir --pass-pipeline='...convert-to-llvm...' -o prog.llvm.mlir
mliruno translate --mlir-to-llvmir prog.llvm.mlir -o prog.ll
mlirllvm -O2 -mtriple=x86_64-linux-gnu prog.ll -o prog.o
```
