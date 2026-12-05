# mlirtarget：导出

mlirtarget 是最后一站：把已经降级的 IR 单向写出为

| 输出 | 来自 | 命令行 |
|---|---|---|
| LLVM IR 文本（`.ll`） | llvm 方言 | `mliruno translate --mlir-to-llvmir` |
| SPIR-V 二进制 | spirv 方言 | `mliruno translate --serialize-spirv` |
| GLSL 源码 | spirv 方言 | `mliruno translate --spirv-to-glsl` |
| GPU 机器码与镜像 | GPU 指令集方言（`agx`、`apple9`、`rdna2` 等） | — |

## 边界

- mlirtarget 不跑 pass，也不依赖 mlirpass：它的输入已经降级好了。
- 它从 mlirformat 读 IR；它写出的 `.ll` 是 mlirllvm 的输入，这是工作区两半唯一的衔接点。
- GPU 指令集：上游有方言的就是方言（在 mlirformat 里），没有的就是这里的 target。

## 布局

| 路径 | 内容 |
|---|---|
| `src/targets/llvmir/` | llvm 方言 → LLVM IR 文本 |
| `src/targets/spirv/` | SPIR-V 序列化 |
| `src/targets/glsl/` | 从 SPIR-V 写出 GLSL |
| `src/dialects/` | 上游没有方言的 GPU 指令集 target，以及镜像的写出 |

> **进行中**：mlirtarget 目前仍有 `Plugin` / `Registry`。第四阶段会去掉它们：导出器直接读 `SSA<O>`，对 op 集合泛型，
> 没有运行时注册表。
