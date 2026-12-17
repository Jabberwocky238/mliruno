//! 架构在 ELF 里的差异

use super::{Aarch64, I386, Riscv, X86_64};
use mlirformat::FixupKind;
use crate::{CallFrame, Layout, Reloc, SectionKind, TargetError};

/// 一条 ELF 重定位（由一处 fixup 映射而来；一处 fixup 可以映射成多条，如 RISC-V 附带 `R_RISCV_RELAX`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfReloc {
    /// 在节里的字节偏移（`r_offset`）
    pub(crate) offset: u64,
    /// 重定位类型（`R_*`）
    pub(crate) r_type: u32,
    pub(crate) addend: i64,
    /// 是否引用 fixup 的目标符号；`false` 时符号下标为 0（如 `R_RISCV_RELAX`）
    pub(crate) symbol: bool,
    /// 地址字段的字节数：REL 格式（没有 addend 字段）把 addend 写进节内容时用
    pub(crate) size: u8,
}

impl ElfReloc {
    /// 节里偏移 `offset` 处、类型 `r_type`、加数 `addend`、地址字段 `size` 字节、引用 fixup 目标符号的重定位。
    /// 外部 crate 实现 [`ElfArch::relocs`] 时经它建
    pub fn new(offset: u64, r_type: u32, addend: i64, size: u8) -> Self {
        Self { offset, r_type, addend, symbol: true, size }
    }

    /// 不引用符号（符号下标为 0，如 `R_RISCV_RELAX`）
    pub fn without_symbol(mut self) -> Self {
        self.symbol = false;
        self
    }
}

/// 一种架构在 ELF 里的差异。Linux 上 glibc 与 musl 的目标文件相同（`ELFOSABI_NONE`），区别在链接阶段。
pub trait ElfArch: Send + Sync {
    /// `e_machine`
    fn machine(&self) -> u16;
    /// 64 位（ELFCLASS64）
    fn class64(&self) -> bool;
    /// 大端
    fn big_endian(&self) -> bool {
        false
    }
    /// `e_flags`
    fn flags(&self) -> u32 {
        0
    }
    /// `EI_OSABI`
    fn os_abi(&self) -> u8 {
        0
    }
    /// 重定位带 addend 字段（RELA）；否则用 REL，addend 写进节内容
    fn rela(&self) -> bool {
        true
    }
    /// 函数在代码节里的对齐
    fn function_align(&self) -> u64;
    /// 代码节对齐时填充的字节
    fn code_fill(&self) -> u8 {
        0
    }
    /// 最内层环头的对齐（字节，0 不对齐）与最多填的字节数（0 不限）：照 LLVM 对该目标的 PrefLoopAlignment /
    /// MaxBytesForLoopAlignment；缺省不对齐（LLVM RISC-V generic / spacemit-x60 的 PrefLoopAlignment 为 1）
    fn loop_align(&self) -> (u64, u64) {
        (0, 0)
    }
    /// 节起点的映射符号（aarch64 / RISC-V 的 `$x` / `$d`，供反汇编器区分代码与数据）；`None` 为不生成
    fn mapping_symbol(&self, kind: SectionKind) -> Option<String> {
        let _ = kind;
        None
    }
    /// 数据布局与代码排布
    fn layout(&self) -> Layout {
        Layout {
            ptr_bytes: if self.class64() { 8 } else { 4 },
            big_endian: self.big_endian(),
            code_align: self.function_align(),
            code_fill: self.code_fill(),
            loop_align: self.loop_align().0,
            loop_max_pad: self.loop_align().1,
            unwind: self.call_frame(),
        }
    }
    /// DWARF 调用帧约定（`.eh_frame` 的 CIE）；`None` 为不出展开信息
    fn call_frame(&self) -> Option<CallFrame> {
        None
    }
    /// 一处 fixup 映射成的 ELF 重定位；不认识的 fixup 报错
    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError>;
}

/// 支持的架构（静态派发，代替 `dyn ElfArch` / `dyn LinkArch`）：运行时才定架构的地方（命令行、目标三元组）用它，
/// 各变体就是各架构自己的类型
#[derive(Debug, Clone)]
pub enum Arch {
    Aarch64(Aarch64),
    X86_64(X86_64),
    I386(I386),
    Riscv(Riscv),
}

impl From<Aarch64> for Arch {
    fn from(a: Aarch64) -> Self {
        Self::Aarch64(a)
    }
}

impl From<X86_64> for Arch {
    fn from(a: X86_64) -> Self {
        Self::X86_64(a)
    }
}

impl From<I386> for Arch {
    fn from(a: I386) -> Self {
        Self::I386(a)
    }
}

impl From<Riscv> for Arch {
    fn from(a: Riscv) -> Self {
        Self::Riscv(a)
    }
}

impl ElfArch for Arch {
    fn machine(&self) -> u16 {
        match self {
            Self::Aarch64(a) => a.machine(),
            Self::X86_64(a) => a.machine(),
            Self::I386(a) => a.machine(),
            Self::Riscv(a) => a.machine(),
        }
    }

    fn class64(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.class64(),
            Self::X86_64(a) => a.class64(),
            Self::I386(a) => a.class64(),
            Self::Riscv(a) => a.class64(),
        }
    }

    fn big_endian(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.big_endian(),
            Self::X86_64(a) => a.big_endian(),
            Self::I386(a) => a.big_endian(),
            Self::Riscv(a) => a.big_endian(),
        }
    }

    fn flags(&self) -> u32 {
        match self {
            Self::Aarch64(a) => a.flags(),
            Self::X86_64(a) => a.flags(),
            Self::I386(a) => a.flags(),
            Self::Riscv(a) => a.flags(),
        }
    }

    fn os_abi(&self) -> u8 {
        match self {
            Self::Aarch64(a) => a.os_abi(),
            Self::X86_64(a) => a.os_abi(),
            Self::I386(a) => a.os_abi(),
            Self::Riscv(a) => a.os_abi(),
        }
    }

    fn rela(&self) -> bool {
        match self {
            Self::Aarch64(a) => a.rela(),
            Self::X86_64(a) => a.rela(),
            Self::I386(a) => a.rela(),
            Self::Riscv(a) => a.rela(),
        }
    }

    fn function_align(&self) -> u64 {
        match self {
            Self::Aarch64(a) => a.function_align(),
            Self::X86_64(a) => a.function_align(),
            Self::I386(a) => a.function_align(),
            Self::Riscv(a) => a.function_align(),
        }
    }

    fn code_fill(&self) -> u8 {
        match self {
            Self::Aarch64(a) => a.code_fill(),
            Self::X86_64(a) => a.code_fill(),
            Self::I386(a) => a.code_fill(),
            Self::Riscv(a) => a.code_fill(),
        }
    }

    fn mapping_symbol(&self, kind: SectionKind) -> Option<String> {
        match self {
            Self::Aarch64(a) => a.mapping_symbol(kind),
            Self::X86_64(a) => a.mapping_symbol(kind),
            Self::I386(a) => a.mapping_symbol(kind),
            Self::Riscv(a) => a.mapping_symbol(kind),
        }
    }

    fn loop_align(&self) -> (u64, u64) {
        match self {
            Self::Aarch64(a) => a.loop_align(),
            Self::X86_64(a) => a.loop_align(),
            Self::I386(a) => a.loop_align(),
            Self::Riscv(a) => a.loop_align(),
        }
    }

    fn layout(&self) -> Layout {
        match self {
            Self::Aarch64(a) => a.layout(),
            Self::X86_64(a) => a.layout(),
            Self::I386(a) => a.layout(),
            Self::Riscv(a) => a.layout(),
        }
    }

    fn call_frame(&self) -> Option<CallFrame> {
        match self {
            Self::Aarch64(a) => a.call_frame(),
            Self::X86_64(a) => a.call_frame(),
            Self::I386(a) => a.call_frame(),
            Self::Riscv(a) => a.call_frame(),
        }
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        match self {
            Self::Aarch64(a) => a.relocs(r),
            Self::X86_64(a) => a.relocs(r),
            Self::I386(a) => a.relocs(r),
            Self::Riscv(a) => a.relocs(r),
        }
    }
}

/// 按 fixup 种类查表；查不到时报错
pub(super) fn lookup(arch: &str, table: &[(FixupKind, u32)], r: &Reloc) -> Result<u32, TargetError> {
    table
        .iter()
        .find(|(k, _)| *k == r.fixup)
        .map(|(_, t)| *t)
        .ok_or_else(|| TargetError::new(alloc::format!("{arch}：不认识的 fixup 种类 {}", r.fixup.0)))
}
