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
//! - IR 文字：` %n, 16[, lsl 12] : <rn 类型> -> <rd 类型>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{asm_gpr, asm_lsl12, flag, flag_attr, gpr_of, int, int_attr, name, phys, same_width};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
    pub(super) imm12: u16,
    pub(super) lsl12: bool,
}

const MASK: u32 = 0x7F80_0000;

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

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let mut attrs = vec![int("imm", f.imm12.into())];
        if f.lsl12 {
            attrs.push(flag("lsl12"));
        }
        let mut results: Vec<Type<'a>> = vec![f.rd.into()];
        if self.flags {
            results.push(Nzcv.into());
        }
        OperationState { attrs, ..OperationState::default() }.operand(f.rn).results(results)
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (&[rn], types) = (op.operands(), op.result_types()) else { return Err(()) };
        let rd = match (types, self.flags) {
            ([rd], false) => Gpr::try_from(rd)?,
            ([rd, nzcv], true) => {
                Nzcv::try_from(nzcv)?;
                Gpr::try_from(rd)?
            }
            _ => return Err(()),
        };
        let imm12 = u16::try_from(int_attr(op, "imm")?).map_err(|_| ())?;
        if imm12 > 0xFFF {
            return Err(());
        }
        Ok(Fields {
            rn,
            rd,
            imm12,
            lsl12: flag_attr(op, "lsl12")?,
        })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let rn = p.value(ssa)?;
        p.expect(",")?;
        let imm12: u16 = p.number()?;
        if imm12 > 0xFFF {
            return p.err("imm 超出 0..=4095");
        }
        let lsl12 = if p.eat(",") {
            if !p.eat_kw("lsl") || p.number::<u32>()? != 12 {
                return p.err("移位只能是 lsl 12");
            }
            true
        } else {
            false
        };
        p.expect(":")?;
        let rn_ty = p.ty()?;
        if Gpr::try_from(&rn_ty).is_err() {
            return p.err("rn 必须是 !aarch64.x / !aarch64.w");
        }
        p.typed(ssa, rn, rn_ty);
        p.expect("->")?;
        let Ok(rd) = Gpr::try_from(&p.ty()?) else { return p.err("rd 必须是 !aarch64.x / !aarch64.w") };
        if self.flags {
            p.expect(",")?;
            if Nzcv::try_from(&p.ty()?).is_err() {
                return p.err("第二个结果必须是 !aarch64.nzcv");
            }
        }
        Ok(Fields { rn, rd, imm12, lsl12 })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let shift = if f.lsl12 { ", lsl 12" } else { "" };
        let nzcv = if self.flags { format!(", {}", Type::from(Nzcv)) } else { String::new() };
        format!(" {}, {}{shift} : {} -> {}{nzcv}", p.value(f.rn), f.imm12, ssa.value_type(f.rn), Type::from(f.rd))
    }

    /// 读入后登记寄存器：读 Rn，写 Rd（与标志）
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, read: impl FnOnce(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> ValueId {
        let v = read(ssa, rn.unit(R31::Sp), rn.into());
        def(rd.def_unit(self.rd31()));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        v
    }

    /// 汇编：本助记符，或本成员的别名
    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let alias = match (m, self.sub, self.flags) {
            _ if m == self.mnemonic => None,
            ("mov", false, false) => Some("mov"),
            ("cmn", false, true) | ("cmp", true, true) => Some("cmp"),
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        let (rd, rn, imm12, lsl12) = match alias {
            Some("mov") => {
                let rd = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let rn = asm_gpr(p, R31::Sp)?;
                if rd.num != Some(31) && rn.num != Some(31) {
                    return p.err("mov 不涉及 SP，不是 add_imm");
                }
                (rd, rn, 0, false)
            }
            Some(_) => {
                // cmp / cmn：Rd 为零寄存器
                let rn = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let imm = imm12(p)?;
                let lsl12 = asm_lsl12(p)?;
                (Gpr { wide: rn.wide, num: Some(31) }, rn, imm, lsl12)
            }
            None => {
                let rd = asm_gpr(p, self.rd31())?;
                p.expect(",")?;
                let rn = asm_gpr(p, R31::Sp)?;
                p.expect(",")?;
                let imm = imm12(p)?;
                (rd, rn, imm, asm_lsl12(p)?)
            }
        };
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let rn = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { rn, rd, imm12, lsl12 })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_of(ssa, f.rn, self.op)?;
        let n = name(rn, R31::Sp, self.op)?;
        let d = name(f.rd, self.rd31(), self.op)?;
        let shift = if f.lsl12 { ", lsl #12" } else { "" };
        let imm = f.imm12;
        Ok(match (self.sub, self.flags) {
            (false, false) if imm == 0 && !f.lsl12 && (f.rd.num == Some(31) || rn.num == Some(31)) => format!("mov {d}, {n}"),
            (false, true) if f.rd.num == Some(31) => format!("cmn {n}, #{imm}{shift}"),
            (true, true) if f.rd.num == Some(31) => format!("cmp {n}, #{imm}{shift}"),
            _ => format!("{} {d}, {n}, #{imm}{shift}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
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
            imm12: ((word >> 10) & 0xFFF) as u16,
            lsl12: (word >> 22) & 1 != 0,
        })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let rn = gpr_of(ssa, f.rn, self.op)?;
        same_width(f.rd, rn, self.op)?;
        if f.imm12 > 0xFFF {
            return Err(PrintError::new(format!("{}: imm 超出 0..=4095", self.op)));
        }
        let word = (f.rd.wide as u32) << 31 | self.bits() | (f.lsl12 as u32) << 22 | (f.imm12 as u32) << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}

/// 汇编里的 `#imm`，0..=4095
fn imm12(p: &mut AsmCursor<'_>) -> Result<u16, ParseError> {
    let imm = p.imm()?;
    if !(0..=0xFFF).contains(&imm) {
        return p.err("imm 超出 0..=4095");
    }
    Ok(imm as u16)
}
