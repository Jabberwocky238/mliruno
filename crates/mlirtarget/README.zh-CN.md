# mlirtarget

[English](README.md) | 中文

mliruno 的目标输出层，依赖 `mlircontext`、`mlirformat`、`moremath`，不依赖 `mlirpass`（与它同层）。

把 IR 输出为产物：ELF 目标文件、汇编文本、静态 ELF 可执行文件（自带链接器）、内存里的代码（JIT，宿主 aarch64 或 x86-64）。
`Target` 决定写什么，`TargetEmitter` 决定写到哪（`OsFile` 或 `Memory`）。Mach-O、COFF、PIE、动态链接、DWARF、SPIR-V 还没做。本 crate 只做**容器**——
布局、符号、重定位、文件头；单条指令的编码由各 op 的 `MCPrint` / `AsmPrint` 负责。输出可定位、可流式，
按函数分块并行。

x86、aarch64、riscv 的指令与 fixup 的目标文件输出由特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv` 开关，缺省都不开。
