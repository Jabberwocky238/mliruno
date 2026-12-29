//! 加减（移位寄存器）一族的共用实现：`add_shift`、`adds_shift`、`sub_shift`、`subs_shift`。不是 op。
//!
//! ```text
//! 31 30 29 28   24 23 22 21 20  16 15    10 9   5 4   0
//! sf op  S  01011  shift  0   Rm    imm6     Rn    Rd
//! ```
//!
//! - shift：0 lsl，1 lsr，2 asr（3 保留）；imm6 小于位宽。三个寄存器编号 31 都是零寄存器（SP 走扩展寄存器形式）。
//! - 设标志的形式多一个结果 `!aarch64.nzcv`。
//! - 别名（优先级从高到低）：`adds`/`subs` 写零寄存器为 `cmn`/`cmp`；`sub`/`subs` 的 Rn 为零寄存器为 `neg`/`negs`。
//! - IR 文字：` %n, %m [shift = 0, amount = 3] : !aarch64.x<1>, !aarch64.x<2> -> !aarch64.x<0>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, StaticSingleAssignment, Ty, ValueId};

use super::common::{asm_gpr, asm_shift, asm_shift_suffix, bits, gpr_read, name, phys};
use super::reg::{Gpr, NZCV_UNIT, R31};
use crate::{AsmCursor, Constraint, McCursor, ParseError, PrintError, Reg, VerifyMsg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 减法（op 位）
    pub(super) sub: bool,
    /// 设标志（S 位）
    pub(super) flags: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) rd: Gpr,
    pub(super) shift: u8,
    pub(super) amount: u8,
}

const MASK: u32 = 0x7F20_0000;

/// 移位种类是 lsl / lsr / asr，移位量小于位宽
pub(super) struct ShiftRange;

impl ShiftRange {
    fn ok(shift: u8, amount: u8, rd: Gpr) -> Result<(), &'static str> {
        if shift > 2 {
            Err("移位只能是 lsl / lsr / asr")
        } else if u32::from(amount) >= bits(rd.wide) {
            Err("移位量超出位宽")
        } else {
            Ok(())
        }
    }
}

impl Constraint<(&u8, &u8, &Gpr)> for ShiftRange {
    fn check(_: &Interners, (shift, amount, rd): (&u8, &u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*shift, *amount, *rd).map_err(|e| String::from(e).into())
    }
}

impl Form {
    const fn bits(&self) -> u32 {
        0x0B00_0000 | (self.sub as u32) << 30 | (self.flags as u32) << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        ShiftRange::ok(f.shift, f.amount, f.rd)
    }

    /// 读入后登记寄存器：读 Rn、Rm，写 Rd（与标志）
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId, mut def: impl FnMut(Option<u32>)) -> (ValueId, ValueId) {
        let ty = rn.ty(ssa.cfg().interners());
        let n = read(ssa, rn.unit(R31::Zr), ty);
        let ty = rm.ty(ssa.cfg().interners());
        let m = read(ssa, rm.unit(R31::Zr), ty);
        def(rd.def_unit(R31::Zr));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        (n, m)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let zr = |wide| Gpr { wide, num: Some(31) };
        let (rd, rn) = match (m, self.sub, self.flags) {
            _ if m == self.mnemonic => {
                let rd = asm_gpr(p, R31::Zr)?;
                p.expect(",")?;
                (rd, asm_gpr(p, R31::Zr)?)
            }
            ("cmn", false, true) | ("cmp", true, true) => {
                let rn = asm_gpr(p, R31::Zr)?;
                (zr(rn.wide), rn)
            }
            ("neg", true, false) | ("negs", true, true) => {
                let rd = asm_gpr(p, R31::Zr)?;
                (rd, zr(rd.wide))
            }
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        let (shift, amount) = asm_shift(p, 3, rd.wide)?;
        p.end_line()?;
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, rd, shift, amount })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let n = name(rn, R31::Zr, self.op)?;
        let mm = name(rm, R31::Zr, self.op)?;
        let sh = asm_shift_suffix(f.shift, f.amount);
        Ok(match (self.sub, self.flags) {
            (false, true) if f.rd.num == Some(31) => format!("cmn {n}, {mm}{sh}"),
            (true, true) if f.rd.num == Some(31) => format!("cmp {n}, {mm}{sh}"),
            (true, _) if rn.num == Some(31) => format!("{} {d}, {mm}{sh}", if self.flags { "negs" } else { "neg" }),
            _ => format!("{} {d}, {n}, {mm}{sh}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn, rm) = (reg(word), reg(word >> 5), reg(word >> 16));
        let f = Fields {
            rd,
            shift: ((word >> 22) & 3) as u8,
            amount: ((word >> 10) & 0x3F) as u8,
            ..Fields::default()
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let mut defs = Vec::new();
        let (n, mv) = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn: n, rm: mv, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | u32::from(f.shift) << 22 | phys(rm, self.op)? << 16 | u32::from(f.amount) << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
