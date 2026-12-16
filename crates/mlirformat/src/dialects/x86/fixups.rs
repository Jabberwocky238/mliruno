//! x86 的 fixup 种类与回填（SPEC 6.9）。不是 op。
//!
//! 种类见 [`X86Fixups`] 的关联常量（mlirtarget 按种类直接映射重定位类型）。
//! 回填只用于目标是块的跳转（`rel8`、`rel32`）：PC 为指令末尾，地址字段在 `at` 处。

use alloc::format;

use crate::{Fixup, FixupKind, Fixups, PrintError};

/// 1 字节 PC 相对（短跳转）
pub(super) const REL8: FixupKind = FixupKind(1);
/// 4 字节 PC 相对（跳转、rip 相对寻址）
pub(super) const REL32: FixupKind = FixupKind(2);
/// 4 字节 PC 相对、经 PLT（`call foo`）
pub(super) const PLT32: FixupKind = FixupKind(3);
/// 2 字节 PC 相对（16 位模式的跳转）
pub(super) const REL16: FixupKind = FixupKind(7);
/// 4 字节绝对地址，符号扩展（无基址或带基址的内存位移）
pub(super) const ABS32S: FixupKind = FixupKind(5);

/// 4 字节绝对地址
const ABS32: FixupKind = FixupKind(4);
/// 8 字节绝对地址（`movabs`）
const ABS64: FixupKind = FixupKind(6);
/// 4 字节 PC 相对、经 GOT
const GOTPCREL: FixupKind = FixupKind(8);
/// 4 字节 PC 相对、经 GOT、可松弛（带 REX 的 `mov`）
const REX_GOTPCRELX: FixupKind = FixupKind(9);
/// 4 字节、线程局部量相对线程指针的偏移（Local Exec 的 `x@TPOFF`）
const TPOFF32: FixupKind = FixupKind(10);

/// x86 的 fixup 回填
#[derive(Debug, Default)]
pub struct X86Fixups;

/// 各 fixup 种类（mlirtarget 据此映射成目标文件的重定位类型）
impl X86Fixups {
    pub const REL8: FixupKind = REL8;
    pub const REL16: FixupKind = REL16;
    pub const REL32: FixupKind = REL32;
    pub const PLT32: FixupKind = PLT32;
    pub const ABS32: FixupKind = ABS32;
    pub const ABS32S: FixupKind = ABS32S;
    pub const ABS64: FixupKind = ABS64;
    pub const GOTPCREL: FixupKind = GOTPCREL;
    pub const REX_GOTPCRELX: FixupKind = REX_GOTPCRELX;
    pub const TPOFF32: FixupKind = TPOFF32;
}

impl Fixups for X86Fixups {
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError> {
        let off = target + f.addend - (f.insn + f.len) as i64;
        match f.kind {
            REL8 => {
                let v = i8::try_from(off).map_err(|_| PrintError::new(format!("短跳转位移 {off} 超出 ±128 字节")))?;
                let b = insn.get_mut(f.at).ok_or_else(|| PrintError::new("rel8 字段越界"))?;
                *b = v as u8;
            }
            REL32 => {
                let v = i32::try_from(off).map_err(|_| PrintError::new(format!("跳转位移 {off} 超出 ±2GB")))?;
                let b = insn.get_mut(f.at..f.at + 4).ok_or_else(|| PrintError::new("rel32 字段越界"))?;
                b.copy_from_slice(&v.to_le_bytes());
            }
            REL16 => {
                let v = i16::try_from(off).map_err(|_| PrintError::new(format!("跳转位移 {off} 超出 ±32KB")))?;
                let b = insn.get_mut(f.at..f.at + 2).ok_or_else(|| PrintError::new("rel16 字段越界"))?;
                b.copy_from_slice(&v.to_le_bytes());
            }
            _ => return Err(PrintError::new(format!("fixup 种类 {} 不能指向块", f.kind.0))),
        }
        Ok(())
    }
}
