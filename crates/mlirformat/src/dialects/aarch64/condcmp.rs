//! 条件比较一族的共用实现：`ccmn_reg`、`ccmn_imm`、`ccmp_reg`、`ccmp_imm`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20    16 15  12 11 10 9   5 4 3    0
//! sf op  1  11010010  Rm/imm5   cond   i  0   Rn  0   nzcv
//! ```
//!
//! - 条件成立时按 Rn 与 Rm（或 imm5）比较（op = 1 减，0 加）设标志，否则标志直接取 `nzcv`。Rn、Rm 编号 31 是零寄存器。
//! - 读旧标志（operand 末尾）、写新标志（唯一结果 `!aarch64.nzcv`），不写通用寄存器。
//! - 没有 Rd，比较的位宽记在属性 `sf` 里（读的位宽由 op 决定，SPEC 6.7）。
//! - IR 文字：` %n, %m, %f [sf = 1, nzcv = 4, cond = 1] : !aarch64.x<0>, !aarch64.x<1>, !aarch64.nzcv -> !aarch64.nzcv`
//!   （立即数形式没有 `%m`，属性多一个 `imm`，排在 `sf` 之后）

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_cond, asm_gpr, cond_name, gpr_read, int, int_attr, ir_parse, ir_print, name, phys, read_nzcv};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 减（CCMP）
    pub(super) sub: bool,
    /// 立即数形式
    pub(super) imm: bool,
}

/// 各成员共有的字段（`rm` 只有寄存器形式用，`imm5` 只有立即数形式用）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// 64 位比较（sf）
    pub(super) wide: bool,
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) imm5: u8,
    pub(super) flags: ValueId,
    pub(super) nzcv: u8,
    pub(super) cond: u8,
}

const MASK: u32 = 0x7FE0_0C10;

impl Form {
    const fn bits(&self) -> u32 {
        0x3A40_0000 | (self.sub as u32) << 30 | (self.imm as u32) << 11
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn check(f: &Fields) -> Result<(), &'static str> {
        if f.imm5 > 31 || f.nzcv > 15 || f.cond > 15 {
            Err("imm5 / nzcv / cond 超出范围")
        } else {
            Ok(())
        }
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.imm { vec![f.rn, f.flags] } else { vec![f.rn, f.rm, f.flags] }
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let mut a = vec![("sf", f.wide.into()), ("nzcv", f.nzcv.into()), ("cond", f.cond.into())];
        if self.imm {
            a.insert(1, ("imm", f.imm5.into()));
        }
        a
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let attrs = self.attrs(f).into_iter().map(|(k, v)| int(k, v as i64)).collect();
        let mut st = OperationState { attrs, ..OperationState::default() };
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.result(Nzcv.into())
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (rn, rm, flags) = match (op.operands(), self.imm) {
            (&[rn, flags], true) => (rn, ValueId::default(), flags),
            (&[rn, rm, flags], false) => (rn, rm, flags),
            _ => return Err(()),
        };
        let [t] = op.result_types() else { return Err(()) };
        Nzcv::try_from(t)?;
        let num = |k| int_attr(op, k).and_then(|v| u8::try_from(v).map_err(|_| ()));
        let imm5 = if self.imm { num("imm")? } else { 0 };
        let wide = match num("sf")? {
            0 => false,
            1 => true,
            _ => return Err(()),
        };
        let f = Fields {
            wide,
            rn,
            rm,
            imm5,
            flags,
            nzcv: num("nzcv")?,
            cond: num("cond")?,
        };
        Self::check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.imm { &["sf", "imm", "nzcv", "cond"] } else { &["sf", "nzcv", "cond"] };
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 3 - self.imm as usize, names)?;
        if !matches!(results.as_slice(), [t] if Nzcv::try_from(t).is_ok()) {
            return p.err("结果必须是 !aarch64.nzcv");
        }
        let a: Vec<u8> = attrs.iter().map(|&v| u8::try_from(v).unwrap_or(u8::MAX)).collect();
        if a[0] > 1 {
            return p.err("sf 只能是 0 / 1");
        }
        let wide = a[0] == 1;
        let f = if self.imm {
            Fields {
                wide,
                rn: operands[0],
                rm: ValueId::default(),
                imm5: a[1],
                flags: operands[1],
                nzcv: a[2],
                cond: a[3],
            }
        } else {
            Fields {
                wide,
                rn: operands[0],
                rm: operands[1],
                imm5: 0,
                flags: operands[2],
                nzcv: a[1],
                cond: a[2],
            }
        };
        if let Err(e) = Self::check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &self.attrs(f), &[Type::from(Nzcv)])
    }

    /// Rn 与（寄存器形式的）Rm
    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Option<Gpr>), PrintError> {
        let rn = gpr_read(ssa, f.rn, f.wide, self.op)?;
        let rm = if self.imm { None } else { Some(gpr_read(ssa, f.rm, f.wide, self.op)?) };
        Nzcv::try_from(ssa.value_type(f.flags) as &Type<'_>).map_err(|()| PrintError::new(format!("{}: 标志操作数不是 !aarch64.nzcv", self.op)))?;
        Self::check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        Ok((rn, rm))
    }

    /// 读入后登记寄存器：读 Rn、Rm、旧标志，写标志
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rn: Gpr, rm: Option<Gpr>, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (ValueId, ValueId, ValueId) {
        let n = read(ssa, rn.unit(R31::Zr), rn.into());
        let m = rm.map_or_else(ValueId::default, |rm| read(ssa, rm.unit(R31::Zr), rm.into()));
        let flags = read_nzcv(ssa, &mut read);
        (n, m, flags)
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rn = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let (rm, imm5) = if self.imm {
            let v = p.imm()?;
            if !(0..=31).contains(&v) {
                return p.err("imm5 超出 0..=31");
            }
            (None, v as u8)
        } else {
            let rm = asm_gpr(p, R31::Zr)?;
            if rm.wide != rn.wide {
                return p.err("寄存器位宽不一致");
            }
            (Some(rm), 0)
        };
        p.expect(",")?;
        let nzcv = p.imm()?;
        if !(0..=15).contains(&nzcv) {
            return p.err("nzcv 超出 0..=15");
        }
        p.expect(",")?;
        let cond = asm_cond(p)?;
        p.end_line()?;
        let (n, m, flags) = self.regs(ssa, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(Some(NZCV_UNIT));
        Ok(Fields {
            wide: rn.wide,
            rn: n,
            rm: m,
            imm5,
            flags,
            nzcv: nzcv as u8,
            cond,
        })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let second = match rm {
            Some(rm) => name(rm, R31::Zr, self.op)?,
            None => format!("#{}", f.imm5),
        };
        Ok(format!("{} {}, {second}, #{}, {}", self.mnemonic, name(rn, R31::Zr, self.op)?, f.nzcv, cond_name(f.cond)))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let wide = word >> 31 != 0;
        let field = ((word >> 16) & 0x1F) as u8;
        let rn = Gpr {
            wide,
            num: Some(((word >> 5) & 0x1F) as u8),
        };
        let rm = (!self.imm).then_some(Gpr { wide, num: Some(field) });
        let (n, m, flags) = self.regs(ssa, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(Some(NZCV_UNIT));
        Ok(Fields {
            wide,
            rn: n,
            rm: m,
            imm5: if self.imm { field } else { 0 },
            flags,
            nzcv: (word & 15) as u8,
            cond: ((word >> 12) & 15) as u8,
        })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let field = match rm {
            Some(rm) => phys(rm, self.op)?,
            None => u32::from(f.imm5),
        };
        let word = (f.wide as u32) << 31 | self.bits() | field << 16 | u32::from(f.cond) << 12 | phys(rn, self.op)? << 5 | u32::from(f.nzcv);
        Ok(word.to_le_bytes().to_vec())
    }
}
