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
- 校验：约束写在 op 定义的 `traits(..)` 里（名字与报错文字同 ODS），由 `IRVerify` 检查，只在需要时调用。
- 访存行为也在那里声明（`Reads`、`Writes`、`Allocates` 等），是别名分析的唯一来源。
- 全部方言都在这里：`mlirformat::dialects::<方言>::<Op>`，一个方言一个文件夹、一个 op 一个文件。
  上游方言（builtin、func、arith、gpu、linalg 等）用 `#[mlir::op]` 定义；aarch64、riscv 的机器指令手写，
  x86 的大多由 `scripts/x86/gen_simd.py` 生成。

x86、aarch64、riscv 的方言由特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv` 开关，缺省都不开。
