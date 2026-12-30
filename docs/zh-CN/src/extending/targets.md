# 目标与容器

`mlirtarget` 从不编码指令，那是 op 的 `MCPrint` 的事。它写的是指令外面的东西。

## 新的输出格式

实现 `Target`。输入放进结构体，`emit` 只管写：

```rust
use functable::Executor;
use mliruno::target::{Module, Target, TargetEmitter, TargetError};

pub struct MyFormat<'i, 'a> { module: Module<'i, 'a> }

impl<E: Executor> Target<E> for MyFormat<'_, '_> {
    fn emit(&self, exec: &E, out: &mut dyn TargetEmitter) -> Result<(), TargetError> {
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

可以照着 `mlirtarget/src/elf/` 里的 `ElfObject` 写：它分批并行编码各函数，一批编好按顺序写出，再编下一批。

## 新的目标文件架构

在自己的 crate 里实现 `ElfArch`（要让内置链接器或 JIT 支持它，再实现 `LinkArch`）：

1. `ElfArch`：机器号、32/64 位、字节序、`e_flags`、函数对齐，以及把一处 fixup 映射成一条或多条重定位的 `relocs`。
   fixup 经 `Reloc` 的取值方法读（`insn`、`len`、`at`、`fixup`、`target`、`addend`），结果用 `ElfReloc::new(offset, r_type, addend, size)` 建
   （`R_RISCV_RELAX` 一类不引用符号的标记重定位再加 `.without_symbol()`）。
2. `LinkArch`：哪些重定位需要 GOT 槽、怎样 `apply`。`RelocValue` 给出 P / S / A 与 GOT（`place`、`symbol`、`addend`、`got_slot`、`got` 等）
   以及常用组合（`sa`、`pc`、`tpa`、`got_pc`）。

```rust
use mliruno::format::FixupKind;
use mliruno::target::{ElfArch, ElfReloc, LinkArch, Linker, Reloc, RelocValue, TargetError};

/// A made-up 32-bit little-endian architecture.
pub struct MyArch;

/// `e_machine` (unofficial number, for illustration)
const EM_MYARCH: u16 = 0x9000;
const R_MY_ABS32: u32 = 1;
const R_MY_PC24: u32 = 2;

/// Fixup kind of the dialect's 24-bit PC-relative branch (see `Fixups`).
const BRANCH24: FixupKind = FixupKind(1);

impl ElfArch for MyArch {
    fn machine(&self) -> u16 {
        EM_MYARCH
    }

    fn class64(&self) -> bool {
        false
    }

    fn function_align(&self) -> u64 {
        4
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        let (r_type, size) = match r.fixup() {
            FixupKind::ABS32 => (R_MY_ABS32, 4),
            BRANCH24 => (R_MY_PC24, 4),
            k => return Err(TargetError::new(format!("myarch: unknown fixup {}", k.0))),
        };
        Ok(vec![ElfReloc::new(r.insn() + u64::from(r.at()), r_type, r.addend(), size)])
    }
}

impl LinkArch for MyArch {
    fn uses_got(&self, _r_type: u32) -> bool {
        false
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let field = data.get_mut(at..at + 4).ok_or("out of range")?;
        let old = u32::from_le_bytes(field.try_into().unwrap());
        let new = match r_type {
            R_MY_ABS32 => v.sa() as u32,
            R_MY_PC24 => {
                let d = v.pc() >> 2;
                if !(-(1 << 23)..1 << 23).contains(&d) {
                    return Err(format!("branch out of range: {d}"));
                }
                (old & 0xFF00_0000) | (d as u32 & 0x00FF_FFFF)
            }
            _ => return Err(format!("unknown relocation {r_type}")),
        };
        field.copy_from_slice(&new.to_le_bytes());
        Ok(())
    }
}

/// The built-in linker and JIT take any `LinkArch` through `for_arch`.
pub fn linker() -> Linker<MyArch> {
    Linker::for_arch(MyArch)
}
```

定义**全局数据**的 op 实现 `GlobalData`，返回 `Global`：

```rust
use mliruno::context::OpId;
use mliruno::format::{Const, Linkage, SsaCfg, SymbolName, mlir};
use mliruno::target::{Global, GlobalData, Init, Layout, TargetError};

/// `mydsp.word @name 42`: a read-only 32-bit word
#[mlir::op(
    "mydsp.word",
    format = "$sym_name $value attr-dict"
)]
pub struct Word {
    pub sym_name: SymbolName,
    #[attr]
    pub value: i64,
}

impl<'a> GlobalData<'a> for Word {
    fn global(&self, ssa: &SsaCfg<'a>, _: OpId, _: &Layout) -> Result<Global, TargetError> {
        let init = Init::Bytes { bytes: (self.value as u32).to_le_bytes().to_vec(), relocs: Vec::new() };
        let name = Const::str_of(ssa.ctx(), self.sym_name.0).unwrap_or("");
        Ok(Global::new(String::from(name), Linkage::External, init, 4).read_only(true))
    }
}
```

`Global::new(name, linkage, init, align)` 建可写数据（放 `.data` / `.bss`），`.read_only(true)`、`.section(Some(..))`、`.thread_local(true)` 改它；
字节里的地址是 `Init::Bytes` 里的 `DataReloc::new(offset, symbol, addend)`。

在建流水线的地方接上：

```rust
let mut builder = ObjectBuilder::new();
builder.data_mut().add::<Word>();                          // 全局数据 op
let writer = ElfWriter::new(MyArch);                       // 目标文件：ElfObject::new(writer, &builder, module)
let linker = Linker::for_arch(MyArch);                     // 内置静态链接器
let jit = JitEngine::for_arch(MyArch)?;                    // JIT（只能是本机架构）
```

`Linker`、`CodeCache`、`JitEngine` 都按架构泛型，缺省是 `Arch`（内置架构）；`new(..)` 仍收内置架构。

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
