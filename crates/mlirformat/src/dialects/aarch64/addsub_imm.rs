//! 加减（立即数）一族的共用实现：`add_imm`、`adds_imm`、`sub_imm`、`subs_imm`。不是 op。
//!
//! ```text
//! 31 30 29 28    23 22 21      10 9   5 4   0
//! sf op  S 100010  sh   imm12     Rn    Rd
//! ```
//!
//! - Rn 的编号 31 是 SP；Rd 的编号 31 在不设标志（S=0）时是 SP，设标志（S=1）时是零寄存器。
//! - 设标志的形式多一个结果：条件标志 `!aarch64.nzcv`。
//! - 别名：`add` 立即数 0、未移位且涉及 SP 时为 `mov`；`adds`/`subs` 写零寄存器时为 `cmn`/`cmp`。
//! - `add` 的立即数可以是 `:lo12:` 符号（[`Lo12`]，SPEC 6.9）：imm12 填 0、不移位，登记 fixup `add_lo12`。
//!   其余三个成员只收数（同 llvm-mc）。
//! - IR 文字：` %n, 16[, lsl 12] : <rn 类型> -> <rd 类型>[, !aarch64.nzcv]`；符号写 ` %n, @foo+16 : ..`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, StaticSingleAssignment, Ty, ValueId};

use super::branch::ADD_LO12;
use super::common::{asm_gpr, asm_lsl12, gpr_read, name, phys};
use super::reg::{Gpr, NZCV_UNIT, R31};
use super::symbol::Lo12;
use crate::{AsmCursor, Constraint, McCursor, McOut, ParseError, PrintError, Reg, Target, VerifyMsg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    /// 完整 op 名
    pub(super) op: &'static str,
    /// 助记符
    pub(super) mnemonic: &'static str,
    /// 减法（op 位）
    pub(super) sub: bool,
    /// 设标志（S 位）
    pub(super) flags: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
    /// 0..=4095，或 `:lo12:` 符号（只有 `add`）
    pub(super) imm: Lo12,
    pub(super) lsl12: bool,
}

const MASK: u32 = 0x7F80_0000;

/// `add` 的立即数在 0..=4095，或是不移位的 `:lo12:` 符号
pub(super) struct AddImmRange;

impl AddImmRange {
    fn ok(imm: &Lo12, lsl12: bool) -> Result<(), &'static str> {
        match imm {
            Lo12::Imm(v) if !(0..=0xFFF).contains(v) => Err("imm 超出 0..=4095"),
            Lo12::Symbol(_) if lsl12 => Err(":lo12: 符号不能再移位"),
            _ => Ok(()),
        }
    }
}

impl Constraint<(&Lo12, &bool)> for AddImmRange {
    fn check(_: &Interners, (imm, lsl12): (&Lo12, &bool)) -> Result<(), VerifyMsg> {
        Self::ok(imm, *lsl12).map_err(|e| String::from(e).into())
    }
}

/// 立即数在 0..=4095
pub(super) struct Imm12Range;

impl Imm12Range {
    fn ok(imm12: u16) -> Result<(), &'static str> {
        if imm12 > 0xFFF { Err("imm 超出 0..=4095") } else { Ok(()) }
    }
}

impl Constraint<(&u16,)> for Imm12Range {
    fn check(_: &Interners, (imm12,): (&u16,)) -> Result<(), VerifyMsg> {
        Self::ok(*imm12).map_err(|e| String::from(e).into())
    }
}

impl Form {
    /// 固定位
    const fn bits(&self) -> u32 {
        0x1100_0000 | (self.sub as u32) << 30 | (self.flags as u32) << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// Rd 编号 31 的含义
    const fn rd31(&self) -> R31 {
        if self.flags { R31::Zr } else { R31::Sp }
    }

    /// 能收 `:lo12:` 符号（`add`）
    const fn lo12(&self) -> bool {
        !self.sub && !self.flags
    }

    /// 编码进 imm12 的数（符号为 0）；不合法时报错
    fn imm12(&self, f: &Fields) -> Result<u32, &'static str> {
        if matches!(f.imm, Lo12::Symbol(_)) && !self.lo12() {
            return Err("只有 add 能写 :lo12: 符号");
        }
        AddImmRange::ok(&f.imm, f.lsl12)?;
        Ok(f.imm.imm().unwrap_or(0) as u32)
    }

    /// 读入后登记寄存器：读 Rn，写 Rd（与标志）
    fn regs(&self, ssa: &mut StaticSingleAssignment<'_>, rd: Gpr, rn: Gpr, read: impl FnOnce(&mut StaticSingleAssignment<'_>, u32, Ty) -> ValueId, mut def: impl FnMut(Option<u32>)) -> ValueId {
        let ty = rn.ty(ssa.cfg().interners());
        let v = read(ssa, rn.unit(R31::Sp), ty);
        def(rd.def_unit(self.rd31()));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        v
    }

    /// 汇编：本助记符，或本成员的别名
    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let alias = match (m, self.sub, self.flags) {
            _ if m == self.mnemonic => None,
            ("mov", false, false) => Some("mov"),
            ("cmn", false, true) | ("cmp", true, true) => Some("cmp"),
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        let (rd, rn, imm, lsl12) = match alias {
            Some("mov") => {
                let rd = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let rn = asm_gpr(p, R31::Sp)?;
                if rd.num != Some(31) && rn.num != Some(31) {
                    return p.err("mov 不涉及 SP，不是 add_imm");
                }
                (rd, rn, Lo12::Imm(0), false)
            }
            Some(_) => {
                // cmp / cmn：Rd 为零寄存器
                let rn = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let imm = asm_imm(p)?;
                let lsl12 = asm_lsl12(p)?;
                (Gpr { wide: rn.wide, num: Some(31) }, rn, imm, lsl12)
            }
            None => {
                let rd = asm_gpr(p, self.rd31())?;
                p.expect(",")?;
                let rn = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let imm = asm_imm(p)?;
                (rd, rn, imm, asm_lsl12(p)?)
            }
        };
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        let mut f = Fields { rd, imm, lsl12, ..Fields::default() };
        self.imm12(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        let mut defs = Vec::new();
        f.rn = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        let n = name(rn, R31::Sp, self.op)?;
        let d = name(f.rd, self.rd31(), self.op)?;
        let shift = if f.lsl12 { ", lsl #12" } else { "" };
        self.imm12(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let imm = match &f.imm {
            Lo12::Imm(v) => format!("#{v}"),
            Lo12::Symbol(s) => Lo12::asm_symbol(s),
        };
        Ok(match (self.sub, self.flags) {
            (false, false) if f.imm == Lo12::Imm(0) && !f.lsl12 && (f.rd.num == Some(31) || rn.num == Some(31)) => format!("mov {d}, {n}"),
            (false, true) if f.rd.num == Some(31) => format!("cmn {n}, {imm}{shift}"),
            (true, true) if f.rd.num == Some(31) => format!("cmp {n}, {imm}{shift}"),
            _ => format!("{} {d}, {n}, {imm}{shift}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn) = (reg(word), reg(word >> 5));
        let mut defs = Vec::new();
        let rn = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields {
            rn,
            rd,
            imm: Lo12::Imm(i64::from((word >> 10) & 0xFFF)),
            lsl12: (word >> 22) & 1 != 0,
        })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        let imm12 = self.imm12(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        out.u32_le((f.rd.wide as u32) << 31 | self.bits() | (f.lsl12 as u32) << 22 | imm12 << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?);
        if let Lo12::Symbol(s) = &f.imm {
            out.fixup(0, ADD_LO12, Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}

/// 汇编里的 `#imm`（0..=4095）或 `:lo12:sym`
fn asm_imm(p: &mut AsmCursor<'_>) -> Result<Lo12, ParseError> {
    if let Some(s) = Lo12::asm_parse_symbol(p)? {
        return Ok(Lo12::Symbol(s));
    }
    let imm = p.imm()?;
    if !(0..=0xFFF).contains(&imm) {
        return p.err("imm 超出 0..=4095");
    }
    Ok(Lo12::Imm(imm))
}
