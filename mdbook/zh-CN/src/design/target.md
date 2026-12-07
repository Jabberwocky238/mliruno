# 目标输出与链接

`mlirtarget` 把 IR 写成文件：ELF 可执行文件、`.o` 目标文件，以后还有 EmitC、SPIR-V、Mach-O、COFF。

## 只做容器

- 单条指令的编码完全由 op 自己的 `MCPrint` / `AsmPrint` 负责。`mlirtarget` 从不编码指令。
- `mlirtarget` 负责指令之上的一切：节和段的布局、符号表、重定位、文件头和模块头。
- 输出是**流式**的，并与执行器配合：每个函数一个任务；用 `Executor::execute_ordered` 在后面的函数还在编码时，
  按顺序写出已完成的函数。输出端是 `Write + Seek`：先写占位的文件头，最后回头修正。

## 目标文件

三层：

- **`Object`**——与格式无关的模型：节（代码 / 数据 / 只读 / bss）、符号（局部 / 全局 / 弱；函数 / 对象 / 无类型）、
  重定位，重定位用方言给出的 **fixup 名字**描述（`Fixups::name`，如 `branch26`、`adrp_page21`）。
- **`ObjectBuilder`**——模块 → `Object`。每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；
  只有声明的成为未定义符号；`sym_visibility = "private"` 为局部。全局数据来自行为 `GlobalData`（表 `DataTable`，
  归 builder 所有、可扩展）；已实现 `memref.global`。
- **`Layout`**——指针字节数、字节序、函数对齐与填充，由 `ElfArch::layout` 给出。

架构差异经 `ElfArch` 给出：机器号、32/64 位、字节序、`e_flags`、REL 还是 RELA，以及 fixup → 重定位的映射
（一处 fixup 可以映射成多条重定位，如 `R_RISCV_RELAX`）。已实现：`Aarch64`（含大端）、`X86_64`、`I386`、`Riscv`（rv32/rv64）。

流式写出与先建 `Object` 再写出逐字节相同。

## 静态链接器

`Linker` 不借助外部链接器生成静态 `ET_EXEC`：

```rust
let mut l = Linker::new(arch);
l.add_object("main.o", &obj)?;          // ObjectBuilder 建出的 Object
l.add_elf("crt1.o", crt1_bytes)?;        // ELF 可重定位文件
l.add_archive("libc.a", &libc_a)?;       // GNU ar 静态库
l.entry("_start");                       // 缺省值
l.link(&mut out)?;                       // out: Write + Seek
```

- 静态库成员按需拉取，直到不再出现新的未定义强引用。
- 强定义覆盖弱定义与 COMMON；两个强定义报错；未定义的弱符号为 0。
- `.text.*` 等按名字归并，COMMON 进 `.bss`，GOT 重定位各占 `.got` 一槽。
- 三个 `PT_LOAD` 段（只读含文件头、可执行、可写）加 `PT_GNU_STACK`。
- `LinkArch` 覆盖 aarch64、x86-64、i386、RISC-V 上 musl 静态链接需要的全部重定位。

验证：`scripts/link-check.sh` 用 ld.lld 和 `Linker` 分别链接生成的目标文件（裸 `_start`，以及与 musl 的
`crt1.o crti.o libc.a crtn.o` 链接的 `main`），四种架构都在 qemu-user 里运行。
