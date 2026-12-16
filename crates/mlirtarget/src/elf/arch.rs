//! 架构在 ELF 里的差异

use mlirformat::FixupKind;
use crate::{CallFrame, Layout, Reloc, SectionKind, TargetError};

/// 一条 ELF 重定位（由一处 fixup 映射而来；一处 fixup 可以映射成多条，如 RISC-V 附带 `R_RISCV_RELAX`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfReloc {
    /// 在节里的字节偏移（`r_offset`）
    pub offset: u64,
    /// 重定位类型（`R_*`）
    pub r_type: u32,
    pub addend: i64,
    /// 是否引用 fixup 的目标符号；`false` 时符号下标为 0（如 `R_RISCV_RELAX`）
    pub symbol: bool,
    /// 地址字段的字节数：REL 格式（没有 addend 字段）把 addend 写进节内容时用
    pub size: u8,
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

/// 按 fixup 种类查表；查不到时报错
pub(super) fn lookup(arch: &str, table: &[(FixupKind, u32)], r: &Reloc) -> Result<u32, TargetError> {
    table
        .iter()
        .find(|(k, _)| *k == r.fixup)
        .map(|(_, t)| *t)
        .ok_or_else(|| TargetError::new(alloc::format!("{arch}：不认识的 fixup 种类 {}", r.fixup.0)))
}
