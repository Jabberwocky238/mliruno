# 目标输出与链接

`mlirtarget` 把 IR 变成产物：ELF 目标文件、静态 ELF 可执行文件、汇编文本，以及内存里可以直接调用的代码（JIT）。
Mach-O、COFF、DWARF、EmitC、SPIR-V、PIE、动态链接还没有。

分成两个 trait。`Target` 决定*写什么*：`ElfObject`、`Linker`、`AsmText`。`TargetEmitter` 决定*写到哪*：`OsFile` 或 `Memory`。
两者任意组合；JIT 就是把目标文件写进 `Memory`，再从那里装载。

```rust
pub trait Target { fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError>; }
pub trait TargetEmitter: Write + Seek {}
```

## 只做容器

- 单条指令的编码完全由 op 自己的 `MCPrint` / `AsmPrint` 负责。`mlirtarget` 从不编码指令。
- `mlirtarget` 负责指令之上的一切：节和段的布局、符号表、重定位、文件头和模块头。
- 输出是**流式**的，并与执行器配合：每个函数一个任务，分批编码，
  一批编好按顺序写出，再编下一批。输出端可以回头改写：先写占位的文件头，最后回头修正。

## 目标文件

三层：

- **`Object`**——与格式无关的模型：节（代码 / 数据 / 只读 / bss）、符号（局部 / 全局 / 弱；函数 / 对象 / 无类型）、
  重定位，重定位用方言给出的 **fixup 名字**描述（`Fixups::name`，如 `branch26`、`adrp_page21`）。
- **`ObjectBuilder`**——模块 → `Object`。每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；
  只有声明的成为未定义符号；符号绑定按 op 的链接属性定。全局数据来自行为 `GlobalData`（表 `DataTable`，
  归 builder 所有）；已实现 `memref.global` 与 `llvm.mlir.global`，包括线程局部变量。
- **`Layout`**——指针字节数、字节序、函数对齐与填充，由 `ElfArch::layout` 给出。

架构差异经 `ElfArch` 给出：机器号、32/64 位、字节序、`e_flags`、REL 还是 RELA，以及 fixup → 重定位的映射
（一处 fixup 可以映射成多条重定位，如 `R_RISCV_RELAX`）。已实现：`Aarch64`（含大端）、`X86_64`、`I386`、`Riscv`（rv32/rv64）。

流式写出与先建 `Object` 再写出逐字节相同。

## 静态链接器

`Linker` 不借助外部链接器生成静态 `ET_EXEC`：

```rust
let mut l = Linker::new(arch);
l.add_object("main.o", &obj)?;          // ObjectBuilder 建出的 Object
l.add_elf("crt1.o", crt1_bytes)?;        // ELF 可重定位文件（Vec<u8>）
l.add_archive("libc.a", &libc_a)?;       // GNU ar 静态库
l.entry("_start");                       // 缺省值
l.emit(&mut OsFile::create("a.out")?, &exec)?;
```

- 静态库成员按需拉取，直到不再出现新的未定义强引用。
- 强定义覆盖弱定义与 COMMON；两个强定义报错；未定义的弱符号为 0。
- `.text.*` 等按名字归并，COMMON 进 `.bss`，GOT 重定位各占 `.got` 一槽。
- 三个 `PT_LOAD` 段（只读含文件头、可执行、可写）加 `PT_GNU_STACK`。
- 链接脚本（`Linker::script`）：`SECTIONS`、`MEMORY`、`PHDRS` 等 GNU ld 的常用子集。
- 链接松弛（RISC-V 的调用与地址、x86-64 的 GOT 读取、aarch64 的 `adrp`）、COMDAT 节组、字符串合并、`.eh_frame` 合并。
- 静态可执行文件的线程局部存储，四种架构都有。
- 覆盖 aarch64、x86-64、i386、RISC-V 上 musl 静态链接需要的全部重定位。

验证：`scripts/link-check.sh` 用 ld.lld 和 `Linker` 分别链接生成的目标文件（裸 `_start`，以及与 musl 的
`crt1.o crti.o libc.a crtn.o` 链接的 `main`），四种架构都在 qemu-user 里运行。`scripts/link-cmp.py` 逐节和 ld.lld 比布局。

## JIT

```rust
let mut jit = JitEngine::new(Aarch64::new())?;
jit.add(&object, &exec, &|name| resolve_in_host(name))?;   // object：任何写出 ELF 的 Target
let f = jit.function("f");                                 // 借用引擎
```

- `CodeCache` 持有可执行内存：分配、装入、失效、回收。它归调用方所有，没有全局状态。
- 每个函数都经一个入口桩调用，换一个函数只要改一个槽。
- 机器码不必来自 ELF 目标文件：用字节、符号和 `CodeReloc`（种类是 ELF 类型号）拼一个 `CodeBlock` 交给 `CodeCache::install`；
  一批一起装用 `install_module`，查符号、填重定位是并行的。
- 猜错后退出编译出的代码：守卫跳到冷块，冷块把活着的值写进调用方给的缓冲区，再返回出口编号。都是普通的 op，不需要栈映射。
  `CodeCache::add_exit` 记下各值的位置和类型；怎么重建帧由你定。
- 代码可以依赖你自己编号的前提（`DependsOn::Premise`）：`invalidate` 之后，新的调用不再进依赖它的代码；已经在执行的照常跑完。
- 在 macOS arm64 与 Linux x86-64 上测过。还没有分层编译。
