# mlirformat

[English](README.md) | 中文

mliruno 的格式层，依赖 `mlircontext` 与 `moremath`。

- `SsaCfg`：整个编译器的基础，所有分析与变换都基于它（op、region、block、value、类型、属性）。
- 六个读写 trait 与三个聚合 trait：
  - `IRParse` / `IRPrint`（聚合 `IR`）：IR 文字；
  - `AsmParse` / `AsmPrint`（聚合 `Asm`）：汇编；
  - `MCParse` / `MCPrint`（聚合 `MC`）：机器码。
- 方言注册：`Dialect` trait 与运行时 `register_op::<T>()`；整段读写 `parse_asm` / `print_asm` / `parse_mc` / `print_mc`
  经稠密编号、助记符表与机器码判定表查找。
- 全部方言都在这里：`mlirformat::dialects::<方言>::<Op>`，一个方言一个文件夹、一个 op 一个文件。
  上游方言（builtin、func、arith、gpu、linalg 等）用 `#[mlir::op]` 定义；目标方言（aarch64）手写。
