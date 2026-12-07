# 目标与容器

`mlirtarget` 从不编码指令——那是你的 op 经 `MCPrint` 做的事。新目标在容器这一侧需要的是：

1. 把方言的 **fixup 名字**映射成重定位类型；
2. 目标文件格式的架构参数；
3. 可选：给内置静态链接器用的链接期重定位填写；
4. 可选：为你自己定义数据的 op 实现全局数据行为。

## 1–2. `ElfArch`：目标文件

```rust
use mliruno::target::{ElfArch, ElfReloc, Layout, Reloc, TargetError};

pub struct MyIsaElf;

impl ElfArch for MyIsaElf {
    fn machine(&self) -> u16 { 0x1234 }             // e_machine
    fn class64(&self) -> bool { true }
    fn function_align(&self) -> u64 { 4 }
    // 可选：big_endian、flags（e_flags）、os_abi、rela、code_fill、mapping_symbol、layout

    /// 一处 fixup → 一条或多条 ELF 重定位（r_type、r_offset、addend）
    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        // r.fixup 是方言给的 fixup 名字，如 "branch" / "call" / "abs64"
        /* 查表，构造 ElfReloc */
    }
}
```

- **fixup 名字**来自你方言里的 `Fixups::name`（见[机器指令 op](machine-ops.md#fixup)）。名字保持与格式无关（`branch26`、`abs64`）；
  ELF 映射放在这里，Mach-O 或 COFF 的映射与它并列。
- `relocs` 决定 `r_offset`（指令起点还是地址字段）与 addend 约定（例如 x86 PC 相对要减去字段到指令末尾的距离）。
  一处 fixup 可以返回多条重定位（RISC-V 附带 `R_RISCV_RELAX`）。
- REL（没有 addend 字段）的架构，由写出器把 addend 写进节内容。

然后和内置架构一样写目标文件：

```rust
ElfWriter::new(MyIsaElf).write_module(&ObjectBuilder::new(), &exec, &dialects, &ctx, &ssa, ssa.top(), &mut out)?;
```

## 3. `LinkArch`：静态链接

要用 `Linker` 而不是外部链接器生成可执行文件，实现 `LinkArch`（它扩展 `ElfArch`）：

| 方法 | 用途 |
| --- | --- |
| `page_size`、`base_address` | 段对齐与缺省装载地址 |
| `uses_got(r_type)` | 哪些重定位需要 `.got` 槽 |
| `implicit_addend(r_type, data, at)` | 从节内容读 addend（REL） |
| `hi_value`、`is_lo_part` | 配对的高 / 低位重定位（RISC-V `pcrel_hi20` / `pcrel_lo12`） |
| `apply(r_type, v, data, at)` | 计算、检查范围、填写 |

```rust
let mut l = Linker::new(MyIsaElf);
l.add_object("main.o", &obj)?;
l.add_archive("libc.a", &libc_a)?;
l.link(&mut std::fs::File::create("a.out")?)?;
```

对同样的输入与 ld.lld 对照，并运行产物（qemu-user 很好用；见仓库里的 `scripts/link-check.sh`）。

## 4. `GlobalData`：定义数据的 op

`ObjectBuilder` 把模块顶层的每个 op 变成代码或数据。函数由 `func.func` 处理；其他 op 必须有 `GlobalData` 实现，否则构建失败。

```rust
use mliruno::target::{Binding, Global, GlobalData, Init, Layout, TargetError};

impl<'a> GlobalData<'a> for MyConstPool {
    fn global(&self, ssa: &SsaCfg<'a>, op: OpId, layout: &Layout) -> Result<Global, TargetError> {
        Ok(Global {
            name: self.sym_name.to_string(),
            binding: Binding::Local,
            init: Init::Bytes { bytes: self.bytes(), relocs: Vec::new() },   // 或 Init::Zero(n) / Init::External
            align: 16,
            read_only: true,
            section: None,                        // 自动选 .rodata / .data / .bss
        })
    }
}

let mut builder = ObjectBuilder::new();
builder.data_mut().add::<MyConstPool>();
```

只读数据进 `.rodata`，可写的全零数据进 `.bss`，其余进 `.data`。数据里的地址成为 `abs64` / `abs32` 重定位。

## 其他输出格式

新的写出器（Mach-O、COFF、EmitC、SPIR-V）与 `ElfWriter` 并列，消费同一个 `Object` 模型。遵循同样的原则：接收执行器，
把函数编码成有序任务，用 `execute_ordered` 流式写出，最后回头修正文件头。
