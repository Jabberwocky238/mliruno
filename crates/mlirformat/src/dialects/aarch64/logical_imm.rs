//! 逻辑运算（位掩码立即数）一族的共用实现：`and_imm`、`orr_imm`、`eor_imm`、`ands_imm`。不是 op。
//!
//! ```text
//! 31 30 29 28    23 22 21    16 15    10 9   5 4   0
//! sf  opc  100100   N   immr     imms     Rn    Rd
//! ```
//!
//! - opc：00 AND，01 ORR，10 EOR，11 ANDS。32 位时 N 必须为 0。
//! - 立即数是“位掩码”：长 2/4/8/16/32/64 位的元素（一段连续的 1 循环右移 immr 位）重复铺满位宽。
//!   op 里存解码后的值（截到位宽），编码时再求 `N:immr:imms`；不能编码的值不能建成 op。
//! - Rn 编号 31 是零寄存器；Rd 编号 31 在 AND/ORR/EOR 是 SP，在 ANDS 是零寄存器。ANDS 多一个结果 `!aarch64.nzcv`。
//! - 别名：ORR 的 Rn 为零寄存器且值不能由 MOVZ / MOVN 装入时为 `mov Rd, #值`（十进制，按位宽有符号）；
//!   ANDS 写零寄存器时为 `tst Rn, #值`。其余立即数按十六进制打印。
//! - IR 文字：` %n [imm = 255] : !aarch64.x<1> -> !aarch64.x<0>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_gpr, asm_imm_width, gpr_read, movn_chunk, movz_chunk, name, phys, signed, truncate};
use super::reg::{Gpr, NZCV_UNIT, R31};
use crate::{AsmCursor, Constraint, McCursor, ParseError, PrintError, Reg, VerifyMsg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opc：0 AND，1 ORR，2 EOR，3 ANDS
    pub(super) opc: u32,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
    /// 解码后的位掩码值（截到位宽）
    pub(super) imm: u64,
}

const MASK: u32 = 0x7F80_0000;
const ORR: u32 = 1;
const ANDS: u32 = 3;

/// 低 `n` 位全 1（`n` ≤ 64）
const fn ones(n: u32) -> u64 {
    if n >= 64 { u64::MAX } else { (1u64 << n) - 1 }
}

/// 在 `size` 位内循环右移
const fn ror(v: u64, r: u32, size: u32) -> u64 {
    if r == 0 { v } else { ((v >> r) | (v << (size - r))) & ones(size) }
}

/// 解码 `N:immr:imms`；保留编码返回 `None`
pub(super) fn decode_bitmask(n: bool, immr: u32, imms: u32, wide: bool) -> Option<u64> {
    if !wide && n {
        return None;
    }
    let combined = (n as u32) << 6 | (!imms & 0x3F);
    if combined == 0 {
        return None;
    }
    let len = 31 - combined.leading_zeros();
    if len < 1 {
        return None;
    }
    let size = 1u32 << len;
    let levels = size - 1;
    let (s, r) = (imms & levels, immr & levels);
    if s == levels {
        return None;
    }
    let mut v = ror(ones(s + 1), r, size);
    let mut filled = size;
    while filled < 64 {
        v |= v << filled;
        filled *= 2;
    }
    Some(truncate(v, wide))
}

/// 编码位掩码值（已截到位宽）：返回 `(N, immr, imms)`；不能编码返回 `None`
pub(super) fn encode_bitmask(value: u64, wide: bool) -> Option<(bool, u32, u32)> {
    let width = if wide { 64 } else { 32 };
    if value == 0 || value == ones(width) {
        return None;
    }
    // 最小的重复周期
    let mut size = width;
    while size > 2 {
        let half = size / 2;
        if value & ones(half) != (value >> half) & ones(half) {
            break;
        }
        size = half;
    }
    let elem = value & ones(size);
    let k = elem.count_ones();
    // elem = ror(ones(k), r)，即 ror(elem, size - r) = ones(k)
    let r = (0..size).find(|&r| ror(elem, (size - r) % size, size) == ones(k))?;
    let imms = (!(size * 2 - 1) & 0x3F) | (k - 1);
    Some((size == 64, r, imms))
}

/// 立即数是这个位宽下能编码的位掩码
pub(super) struct BitMask;

impl BitMask {
    fn ok(imm: u64, rd: Gpr) -> Result<(), &'static str> {
        encode_bitmask(imm, rd.wide).map(|_| ()).ok_or("立即数不是可编码的位掩码")
    }
}

impl Constraint<(&u64, &Gpr)> for BitMask {
    fn check(_: &Interners, (imm, rd): (&u64, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*imm, *rd).map_err(|e| String::from(e).into())
    }
}

impl Form {
    const fn bits(&self) -> u32 {
        0x1200_0000 | self.opc << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn flags(&self) -> bool {
        self.opc == ANDS
    }

    /// Rd 编号 31 的含义
    const fn rd31(&self) -> R31 {
        if self.flags() { R31::Zr } else { R31::Sp }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        BitMask::ok(f.imm, f.rd)
    }

    /// 读入后登记寄存器：读 Rn，写 Rd（与标志）
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, read: impl FnOnce(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId, mut def: impl FnMut(Option<u32>)) -> ValueId {
        let ty = rn.ty(ssa.cfg().interners());
        let v = read(ssa, rn.unit(R31::Zr), ty);
        def(rd.def_unit(self.rd31()));
        if self.flags() {
            def(Some(NZCV_UNIT));
        }
        v
    }

    /// ORR 打印成 `mov` 的条件：Rn 为零寄存器，且值不能由 MOVZ / MOVN 装入
    fn mov_alias(rn: Gpr, imm: u64) -> bool {
        rn.num == Some(31) && movz_chunk(imm, rn.wide).is_none() && movn_chunk(imm, rn.wide).is_none()
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let (rd, rn, imm) = match (m, self.opc) {
            _ if m == self.mnemonic => {
                let rd = asm_gpr(p, self.rd31())?;
                p.expect(",")?;
                let rn = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                (rd, rn, asm_imm_width(p, rd.wide)?)
            }
            ("mov", ORR) => {
                let rd = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let rn = Gpr { wide: rd.wide, num: Some(31) };
                let imm = asm_imm_width(p, rd.wide)?;
                if !Self::mov_alias(rn, imm) {
                    return p.err("该值由 movz / movn 装入");
                }
                (rd, rn, imm)
            }
            ("tst", ANDS) => {
                let rn = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                (Gpr { wide: rn.wide, num: Some(31) }, rn, asm_imm_width(p, rn.wide)?)
            }
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        let f = Fields { rn: ValueId::default(), rd, imm };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let rn = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        let n = name(rn, R31::Zr, self.op)?;
        let d = name(f.rd, self.rd31(), self.op)?;
        Ok(match self.opc {
            ORR if Self::mov_alias(rn, f.imm) => format!("mov {d}, #{}", signed(f.imm, f.rd.wide)),
            ANDS if f.rd.num == Some(31) => format!("tst {n}, #{:#x}", f.imm),
            _ => format!("{} {d}, {n}, #{:#x}", self.mnemonic, f.imm),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let wide = word >> 31 != 0;
        let Some(imm) = decode_bitmask((word >> 22) & 1 != 0, (word >> 16) & 0x3F, (word >> 10) & 0x3F, wide) else {
            return p.err("保留的位掩码编码");
        };
        p.advance(4);
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn) = (reg(word), reg(word >> 5));
        let mut defs = Vec::new();
        let rn = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn, rd, imm })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        let Some((n, immr, imms)) = encode_bitmask(f.imm, f.rd.wide) else {
            return Err(PrintError::new(format!("{}: 立即数 {:#x} 不是可编码的位掩码", self.op, f.imm)));
        };
        let word = (f.rd.wide as u32) << 31 | self.bits() | (n as u32) << 22 | immr << 16 | imms << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全部 64 位编码解码再编码不变；32 位同理
    #[test]
    fn bitmask_round_trip() {
        let mut values = [alloc::collections::BTreeSet::new(), alloc::collections::BTreeSet::new()];
        for wide in [false, true] {
            for n in [false, true] {
                for immr in 0..64 {
                    for imms in 0..64 {
                        if !wide && immr >= 32 {
                            continue;
                        }
                        let Some(v) = decode_bitmask(n, immr, imms, wide) else { continue };
                        let (n2, r2, s2) = encode_bitmask(v, wide).unwrap();
                        assert_eq!(decode_bitmask(n2, r2, s2, wide), Some(v));
                        values[wide as usize].insert(v);
                    }
                }
            }
        }
        // 可编码的不同值：32 位 1302 个，64 位 5334 个
        assert_eq!(values.map(|s| s.len()), [1302, 5334]);
    }

    #[test]
    fn not_encodable() {
        assert!(encode_bitmask(0, true).is_none());
        assert!(encode_bitmask(u64::MAX, true).is_none());
        assert!(encode_bitmask(0xFFFF_FFFF, false).is_none());
        assert!(encode_bitmask(0x5, true).is_none());
        assert!(encode_bitmask(0x1234, true).is_none());
    }
}
