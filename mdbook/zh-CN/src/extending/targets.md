# 目标与容器

`mlirtarget` 从不编码指令，那是 op 的 `MCPrint` 的事。它写的是指令外面的东西。

## 新的输出格式

实现 `Target`。输入放进结构体，`emit` 只管写：

```rust
use mliruno::format::Exec;
use mliruno::target::{Module, Target, TargetEmitter, TargetError};

pub struct MyFormat<'i, 'a> { module: Module<'i, 'a> }

impl Target for MyFormat<'_, '_> {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &dyn Exec) -> Result<(), TargetError> {
        // 接收执行器，把各函数编码成有序任务，完成一个写一个，
        // 最后回头修正文件头
        todo!()
    }
}
```

之后写文件和写内存都能用：

```rust
MyFormat { module }.emit(&mut OsFile::create("out.bin")?, &exec)?;
```

可以照着 `mlirtarget/src/elf/` 里的 `ElfObject` 写：它对各函数调 `Exec::execute_ordered`，一个函数和它前面的都编好了就立刻写出。

## 新的目标文件架构

**目前没法在自己的 crate 里做。** `ElfArch`、`LinkArch` 虽然是公开 trait，但它们要返回的重定位类型 `ElfReloc` 没有公开的构造函数，
`Linker` 和 `JitEngine` 也只接受内置架构（`Aarch64`、`X86_64`、`I386`、`Riscv`）。`GlobalData` 也一样：它的结果类型 `Global` 在
`mlirtarget` 外面建不出来。在这一点改好之前，要在 `mlirtarget` 内部添加：

1. `mlirtarget/src/elf/<架构>.rs`：实现 `ElfArch`——机器号、32/64 位、字节序、`e_flags`、函数对齐，以及把一处 fixup 映射成一条或多条重定位的 `relocs`。
2. `mlirtarget/src/link/<架构>.rs`：要让内置链接器支持它，再实现 `LinkArch`。
3. 给 `Arch` 加一个变体。

| `LinkArch` 的方法 | 用途 |
| --- | --- |
| `page_size`、`base_address` | 段对齐与缺省装载地址 |
| `uses_got(r_type)` | 哪些重定位需要 `.got` 槽 |
| `implicit_addend(r_type, data, at)` | 从节内容读 addend（REL） |
| `hi_value`、`is_lo_part` | 成对的高 / 低位重定位（RISC-V `pcrel_hi20` / `pcrel_lo12`） |
| `tp_offset`、`tls_got` | 线程局部存储 |
| `apply(r_type, v, data, at)` | 算值、查范围、回填 |

注意：

- **fixup 名字**来自方言的 `Fixups::name`（见[机器指令 op](machine-ops.md#fixup)）。名字要与格式无关（`branch26`、`abs64`）；
  ELF 的映射放在这里，Mach-O 或 COFF 的映射以后和它并列。
- `relocs` 决定 `r_offset`（指令起点还是地址字段）和 addend 的约定（x86 的 PC 相对要减去字段到指令末尾的距离）。
- REL（没有 addend 字段）的架构，由写出器把 addend 写进节内容。
- 用同样的输入和 ld.lld 对照，并运行结果：`scripts/link-check.sh`、`scripts/link-cmp.py`。

## 定义数据的 op

`ObjectBuilder` 把模块顶层的每个 op 变成代码或数据。`func.func` 是代码，`memref.global` 与 `llvm.mlir.global` 是数据，其他一律报错。
只读数据进 `.rodata`，可写的全零数据进 `.bss`，其余进 `.data`；数据里的地址成为 `abs64` / `abs32` 重定位。
在自己的 crate 里，先把数据 op 下降成这两种之一。
