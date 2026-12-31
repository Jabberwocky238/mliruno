//! riscv 的 fixup 种类与回填（SPEC 6.9）。不是 op。
//!
//! 名字按 mlirtarget 预定的（`mlirtarget/src/elf/riscv.rs`）：`branch`、`jal`、`call`、`pcrel_hi20`、`pcrel_lo12_i`、
//! `pcrel_lo12_s`、`hi20`、`lo12_i`、`lo12_s`、`got_hi20`、`rvc_branch`、`rvc_jump`、`tprel_hi20`、`tprel_lo12_i`、`tprel_lo12_s`。
//! 回填只用于目标是块的跳转（`branch`、`jal`、`call`、`rvc_branch`、`rvc_jump`）：PC 为本指令开头，位移以字节计、须为偶数。

use alloc::format;
use alloc::string::String;

use crate::{Fixup, FixupKind, Fixups, PrintError};

/// 条件跳转：B 型 13 位位移
pub(super) const BRANCH: FixupKind = FixupKind(1);
/// `jal` / `j`：J 型 21 位位移
pub(super) const JAL: FixupKind = FixupKind(2);
/// `call`：`auipc ra` + `jalr ra` 一对，登记在 `auipc` 上
pub(super) const CALL: FixupKind = FixupKind(3);
/// `auipc` 的 `%pcrel_hi(foo)`
pub(super) const PCREL_HI20: FixupKind = FixupKind(4);
/// I 型立即数的 `%pcrel_lo(..)`：目标是配对的 `auipc`（取它那处 `pcrel_hi20` 的值的低 12 位）
pub(super) const PCREL_LO12_I: FixupKind = FixupKind(5);
/// S 型立即数的 `%pcrel_lo(..)`
pub(super) const PCREL_LO12_S: FixupKind = FixupKind(6);
/// `lui` 的 `%hi(foo)`
pub(super) const HI20: FixupKind = FixupKind(7);
/// I 型立即数的 `%lo(foo)`（`addi`、取数、`jalr`）
pub(super) const LO12_I: FixupKind = FixupKind(8);
/// S 型立即数的 `%lo(foo)`（存数）
pub(super) const LO12_S: FixupKind = FixupKind(9);
/// `c.beqz` / `c.bnez`：9 位位移
pub(super) const RVC_BRANCH: FixupKind = FixupKind(11);
/// `c.j`：12 位位移
pub(super) const RVC_JUMP: FixupKind = FixupKind(12);

/// `lui` 的 `%tprel_hi(x)`
pub(super) const TPREL_HI20: FixupKind = FixupKind(13);
/// I 型立即数的 `%tprel_lo(x)`
pub(super) const TPREL_LO12_I: FixupKind = FixupKind(14);
/// S 型立即数的 `%tprel_lo(x)`
pub(super) const TPREL_LO12_S: FixupKind = FixupKind(15);

/// riscv 的 fixup 回填
#[derive(Debug, Default)]
pub struct RiscvFixups;

/// 各 fixup 种类（mlirtarget 据此映射成目标文件的重定位类型）
impl RiscvFixups {
    pub const BRANCH: FixupKind = BRANCH;
    pub const JAL: FixupKind = JAL;
    pub const CALL: FixupKind = CALL;
    pub const PCREL_HI20: FixupKind = PCREL_HI20;
    pub const PCREL_LO12_I: FixupKind = PCREL_LO12_I;
    pub const PCREL_LO12_S: FixupKind = PCREL_LO12_S;
    pub const HI20: FixupKind = HI20;
    pub const LO12_I: FixupKind = LO12_I;
    pub const LO12_S: FixupKind = LO12_S;
    /// `auipc` 取 GOT 项地址的高 20 位
    pub const GOT_HI20: FixupKind = FixupKind(10);
    pub const RVC_BRANCH: FixupKind = RVC_BRANCH;
    pub const RVC_JUMP: FixupKind = RVC_JUMP;
    pub const TPREL_HI20: FixupKind = TPREL_HI20;
    pub const TPREL_LO12_I: FixupKind = TPREL_LO12_I;
    pub const TPREL_LO12_S: FixupKind = TPREL_LO12_S;
}

/// B 型位移编进位 31:25、11:7（`off` 为偶数，13 位有符号）
pub(super) const fn enc_b(off: i64) -> u32 {
    let v = off as u32;
    ((v >> 12) & 1) << 31 | ((v >> 5) & 0x3F) << 25 | ((v >> 1) & 0xF) << 8 | ((v >> 11) & 1) << 7
}

/// B 型位移
pub(super) const fn dec_b(w: u32) -> i64 {
    let v = ((w >> 31) & 1) << 12 | ((w >> 7) & 1) << 11 | ((w >> 25) & 0x3F) << 5 | ((w >> 8) & 0xF) << 1;
    ((v << 19) as i32 >> 19) as i64
}

/// J 型位移编进位 31:12（`off` 为偶数，21 位有符号）
pub(super) const fn enc_j(off: i64) -> u32 {
    let v = off as u32;
    ((v >> 20) & 1) << 31 | ((v >> 1) & 0x3FF) << 21 | ((v >> 11) & 1) << 20 | ((v >> 12) & 0xFF) << 12
}

/// J 型位移
pub(super) const fn dec_j(w: u32) -> i64 {
    let v = ((w >> 31) & 1) << 20 | ((w >> 12) & 0xFF) << 12 | ((w >> 20) & 1) << 11 | ((w >> 21) & 0x3FF) << 1;
    ((v << 11) as i32 >> 11) as i64
}

/// 字节位移 `off` 能否放进 `bits` 位（含符号位、最低位恒 0）的字段
pub(super) fn check_offset(off: i64, bits: u32) -> Result<(), String> {
    if off & 1 != 0 {
        return Err(format!("跳转位移 {off} 不是偶数"));
    }
    let half = 1i64 << (bits - 1);
    if off < -half || off >= half {
        return Err(format!("跳转位移 {off} 超出 ±{half} 字节"));
    }
    Ok(())
}

/// `auipc` + `jalr`/`addi` 一对的 (hi20, lo12)：`hi << 12` 加有符号的 `lo` 等于 `off`
pub(super) const fn split_hi_lo(off: i64) -> (u32, i64) {
    let hi = (off + 0x800) >> 12;
    ((hi as u32) & 0xF_FFFF, off - (hi << 12))
}

impl Fixups for RiscvFixups {
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError> {
        let off = target - f.insn as i64;
        let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        match f.kind {
            BRANCH | JAL => {
                let (bits, enc): (u32, fn(i64) -> u32) = if f.kind == BRANCH { (13, enc_b) } else { (21, enc_j) };
                check_offset(off, bits).map_err(PrintError::new)?;
                let b = insn.get_mut(..4).ok_or_else(|| PrintError::new("riscv 指令应为 4 字节"))?;
                let w = word(b) | enc(off);
                b.copy_from_slice(&w.to_le_bytes());
            }
            RVC_BRANCH | RVC_JUMP => {
                let (bits, layout) = if f.kind == RVC_BRANCH { (9, super::rvc::L_B) } else { (12, super::rvc::L_J) };
                check_offset(off, bits).map_err(PrintError::new)?;
                let b = insn.get_mut(..2).ok_or_else(|| PrintError::new("压缩指令应为 2 字节"))?;
                let h = u16::from_le_bytes([b[0], b[1]]) | super::rvc::scatter(layout, off);
                b.copy_from_slice(&h.to_le_bytes());
            }
            CALL => {
                if insn.len() != 8 {
                    return Err(PrintError::new("call 应为 8 字节"));
                }
                if !(-(1i64 << 31) - 0x800..(1i64 << 31) - 0x800).contains(&off) {
                    return Err(PrintError::new(format!("call 位移 {off} 超出 ±2GB")));
                }
                let (hi, lo) = split_hi_lo(off);
                let a = word(&insn[..4]) | hi << 12;
                let j = word(&insn[4..]) | super::common::enc_i(lo);
                insn[..4].copy_from_slice(&a.to_le_bytes());
                insn[4..].copy_from_slice(&j.to_le_bytes());
            }
            _ => return Err(PrintError::new(format!("fixup 种类 {} 不能指向块", f.kind.0))),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets() {
        for off in [0, 2, -2, 4094, -4096, 2048, -2048] {
            assert_eq!(dec_b(enc_b(off)), off, "{off}");
        }
        for off in [0, 2, -2, (1 << 20) - 2, -(1 << 20), 2048, 4096] {
            assert_eq!(dec_j(enc_j(off)), off, "{off}");
        }
        assert!(check_offset(4096, 13).is_err());
        assert!(check_offset(3, 13).is_err());
        assert_eq!(split_hi_lo(0x800), (1, -0x800));
        assert_eq!(split_hi_lo(-4), (0, -4));
    }
}
