//! 带进位加减一族的共用实现：`adc`、`adcs`、`sbc`、`sbcs`。不是 op。
//!
//! ```text
//! 31 30 29 28      21 20  16 15    10 9   5 4   0
//! sf op  S  11010000    Rm   000000    Rn    Rd
//! ```
//!
//! - 读进位（条件标志，operand 末尾）；设标志的形式多一个结果 `!aarch64.nzcv`。三个寄存器编号 31 都是零寄存器。
//! - 别名：`sbc`/`sbcs` 的 Rn 为零寄存器时为 `ngc`/`ngcs`。
//! - IR 文字：` %n, %m, %f : !aarch64.x<1>, !aarch64.x<2>, !aarch64.nzcv -> !aarch64.x<0>[, !aarch64.nzcv]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_of, gpr_result, ir_parse, ir_print, name, phys, read_nzcv, same_width};
use super::reg::{Gpr, NZCV_UNIT, Nzcv, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 减（op 位）
    pub(super) sub: bool,
    /// 设标志（S 位）
    pub(super) flags: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) carry: ValueId,
    pub(super) rd: Gpr,
}

const MASK: u32 = 0x7FE0_FC00;

impl Form {
    const fn bits(&self) -> u32 {
        0x1A00_0000 | (self.sub as u32) << 30 | (self.flags as u32) << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn results<'a>(&self, rd: Gpr) -> Vec<Type<'a>> {
        let mut r: Vec<Type<'a>> = vec![rd.into()];
        if self.flags {
            r.push(Nzcv.into());
        }
        r
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        OperationState::default().operand(f.rn).operand(f.rm).operand(f.carry).results(self.results(f.rd))
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let &[rn, rm, carry] = op.operands() else { return Err(()) };
        Ok(Fields {
            rn,
            rm,
            carry,
            rd: gpr_result(op.result_types(), self.flags)?,
        })
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, results, .. } = ir_parse(ssa, p, 3, &[])?;
        let Ok(rd) = gpr_result(&results, self.flags) else { return p.err("结果类型不对") };
        Ok(Fields {
            rn: operands[0],
            rm: operands[1],
            carry: operands[2],
            rd,
        })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[f.rn, f.rm, f.carry], &[], &self.results(f.rd))
    }

    fn sources(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_of(ssa, f.rn, self.op)?, gpr_of(ssa, f.rm, self.op)?);
        same_width(f.rd, rn, self.op)?;
        same_width(f.rd, rm, self.op)?;
        Nzcv::try_from(ssa.value_type(f.carry) as &Type<'_>).map_err(|()| PrintError::new(format!("{}: 进位操作数不是 !aarch64.nzcv", self.op)))?;
        Ok((rn, rm))
    }

    /// 读入后登记寄存器：读 Rn、Rm、进位，写 Rd（与标志）
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, rm: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let n = read(ssa, rn.unit(R31::Zr), rn.into());
        let m = read(ssa, rm.unit(R31::Zr), rm.into());
        let carry = read_nzcv(ssa, &mut read);
        def(rd.def_unit(R31::Zr));
        if self.flags {
            def(Some(NZCV_UNIT));
        }
        Fields { rn: n, rm: m, carry, rd }
    }

    /// 别名 `ngc` / `ngcs`
    const fn neg(&self) -> Option<&'static str> {
        match (self.sub, self.flags) {
            (true, false) => Some("ngc"),
            (true, true) => Some("ngcs"),
            _ => None,
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let rd = if m == self.mnemonic || Some(m) == self.neg() {
            asm_gpr(p, R31::Zr)?
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        p.expect(",")?;
        let rn = if m == self.mnemonic {
            let rn = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            rn
        } else {
            Gpr { wide: rd.wide, num: Some(31) }
        };
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let f = self.regs(ssa, rd, rn, rm, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let mm = name(rm, R31::Zr, self.op)?;
        Ok(match self.neg() {
            Some(a) if rn.num == Some(31) => format!("{a} {d}, {mm}"),
            _ => format!("{} {d}, {}, {mm}", self.mnemonic, name(rn, R31::Zr, self.op)?),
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
        let mut defs = Vec::new();
        let f = self.regs(ssa, reg(word), reg(word >> 5), reg(word >> 16), |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(f)
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | phys(rm, self.op)? << 16 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
