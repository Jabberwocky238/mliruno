//! x86-64（`EM_X86_64`，RELA）与 i386（`EM_386`，REL）。
//!
//! fixup 种类见 x86 方言的 `X86Fixups`（`REL8`、`REL32`、`PLT32`、`ABS32`、`ABS32S`、`ABS64` …）与数据用的共用种类 `FixupKind::ABS64` 等。
//! PC 相对的基准是指令末尾，所以 addend 再减去地址字段到指令末尾的距离；r_offset 是地址字段本身的偏移。

use mlirformat::FixupKind;
#[cfg(feature = "dialect-x86")]
use mlirformat::dialects::x86::X86Fixups;
use super::{ElfArch, ElfReloc};
use crate::{CallFrame, Reloc, TargetError};

/// x86-64
#[derive(Debug, Clone, Copy, Default)]
pub struct X86_64;

/// i386
#[derive(Debug, Clone, Copy, Default)]
pub struct I386;

/// (fixup 种类, 类型, 字段字节数, PC 相对)
pub(super) type Row = (FixupKind, u32, u8, bool);

pub(super) const X86_64_RELOCS: &[Row] = &[
    (FixupKind::ABS64, 1, 8, false),   // R_X86_64_64
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::ABS64, 1, 8, false),   // R_X86_64_64
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::REL32, 2, 4, true),    // R_X86_64_PC32
    (FixupKind::PREL32, 2, 4, false),  // R_X86_64_PC32（数据字段本身为基准，`.eh_frame` 用）
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::PLT32, 4, 4, true),    // R_X86_64_PLT32
    (FixupKind::ABS32, 10, 4, false),  // R_X86_64_32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::ABS32, 10, 4, false),  // R_X86_64_32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::ABS32S, 11, 4, false), // R_X86_64_32S
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::REL8, 15, 1, true),    // R_X86_64_PC8
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::GOTPCREL, 9, 4, true),       // R_X86_64_GOTPCREL
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::REX_GOTPCRELX, 42, 4, true), // R_X86_64_REX_GOTPCRELX
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::TPOFF32, 23, 4, false),      // R_X86_64_TPOFF32
];

pub(super) const I386_RELOCS: &[Row] = &[
    (FixupKind::ABS32, 1, 4, false), // R_386_32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::ABS32, 1, 4, false), // R_386_32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::REL32, 2, 4, true),  // R_386_PC32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::PLT32, 4, 4, true),  // R_386_PLT32
    #[cfg(feature = "dialect-x86")]
    (X86Fixups::REL8, 23, 1, true),  // R_386_PC8
];

fn x86(arch: &str, table: &[Row], r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
    let &(_, r_type, size, pc) = table.iter().find(|row| row.0 == r.fixup).ok_or_else(|| TargetError::new(alloc::format!("{arch}：不认识的 fixup 种类 {}", r.fixup.0)))?;
    // PC 相对：链接器算的是 S + A - P（P 为字段地址），而 CPU 的基准是指令末尾
    let addend = if pc { r.addend - i64::from(r.len - r.at) } else { r.addend };
    Ok(vec![ElfReloc::new(r.insn + u64::from(r.at), r_type, addend, size)])
}

impl X86_64 {
    /// ELF 机器号（`e_machine`）
    pub(crate) const EM: u16 = 62;
}

impl ElfArch for X86_64 {
    fn machine(&self) -> u16 {
        Self::EM
    }

    fn class64(&self) -> bool {
        true
    }

    fn function_align(&self) -> u64 {
        16
    }

    /// 最内层环头 16 字节对齐、不限填充（LLVM X86ISelLowering：setPrefLoopAlignment(Align(16))，MaxBytesForAlignment 缺省 0）
    fn loop_align(&self) -> (u64, u64) {
        (16, 0)
    }

    fn code_fill(&self) -> u8 {
        0x90 // nop
    }

    /// SysV x86-64 DWARF：返回地址列 16，进入时 CFA = rsp + 8、返回地址在 CFA - 8
    fn call_frame(&self) -> Option<CallFrame> {
        Some(CallFrame { code_align: 1, data_align: -8, ra_column: 16, cfa_reg: 7, cfa_offset: 8, ra_saved: Some(-8) })
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        x86("x86-64", X86_64_RELOCS, r)
    }
}

impl I386 {
    /// ELF 机器号（`e_machine`）
    pub(crate) const EM: u16 = 3;
}

impl ElfArch for I386 {
    fn machine(&self) -> u16 {
        Self::EM
    }

    fn class64(&self) -> bool {
        false
    }

    fn rela(&self) -> bool {
        false
    }

    fn function_align(&self) -> u64 {
        16
    }

    /// 最内层环头 16 字节对齐、不限填充（LLVM X86ISelLowering：setPrefLoopAlignment(Align(16))，MaxBytesForAlignment 缺省 0）
    fn loop_align(&self) -> (u64, u64) {
        (16, 0)
    }

    fn code_fill(&self) -> u8 {
        0x90
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        x86("i386", I386_RELOCS, r)
    }
}
