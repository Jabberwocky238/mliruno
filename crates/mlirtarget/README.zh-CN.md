# mlirtarget

[English](README.md) | 中文

mliruno 的目标输出层，依赖 `mlircontext`、`mlirformat`、`moremath`，不依赖 `mlirpass`（与它同层）。

通过 trait 与目标约束，把 IR 输出为目标内容：ELF、.o、EmitC、SPIR-V、x86 等。本 crate 只做**容器**——
布局、符号、重定位、文件头；单条指令的编码由各 op 的 `MCPrint` / `AsmPrint` 负责。输出可定位、可流式，
按函数分块并行。
