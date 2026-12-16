//! `aarch64.extr`：EXTR，`extr <Rd>, <Rn>, <Rm>, #lsb`；别名 `ror <Rd>, <Rs>, #sh`（Rn 与 Rm 为同一寄存器）。
//!
//! ```text
//! 31 30 29 28    23 22 21 20  16 15    10 9   5 4   0
//! sf  0  0  100111  N   0    Rm    imms     Rn    Rd
//! ```
//!
//! - 结果是 `Rn:Rm` 拼接后从第 lsb 位起取一个位宽；N 必须等于 sf，lsb 小于位宽。三个寄存器编号 31 都是零寄存器。
//! - IR 文字：` %n, %m [lsb = 12] : !aarch64.x<5>, !aarch64.x<6> -> !aarch64.x<4>`

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Context, Interners, Op, Operation, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, bits, gpr_read, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// EXTR
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Extr {
    /// 高半部分 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 低半部分 Rm（编号 31 为零寄存器）
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 取出的最低位位置
    pub lsb: u8,
}

const OP: &str = "aarch64.extr";
const MASK: u32 = 0x7FA0_0000;
const BITS: u32 = 0x1380_0000;

impl Extr {
    fn check(&self) -> Result<(), &'static str> {
        if u32::from(self.lsb) >= bits(self.rd.wide) { Err("lsb 超出位宽") } else { Ok(()) }
    }

    /// 两个操作数的寄存器，按 Rd 的位宽读
    fn sources(&self, ssa: &SsaCfg<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_read(ssa, self.rn, self.rd.wide, OP)?, gpr_read(ssa, self.rm, self.rd.wide, OP)?);
        self.check().map_err(|e| PrintError::new(format!("{OP}: {e}")))?;
        Ok((rn, rm))
    }
}

impl<'a> Op<'a> for Extr {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "extr";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState {
            attrs: vec![NamedAttr::int("lsb", self.lsb.into())],
            ..OperationState::default()
        }
        .operand(self.rn)
        .operand(self.rm)
        .result_ty(itn.legacy_ty(&Type::from(self.rd)))
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        if &**op.name() != OP {
            return Err(());
        }
        let &[rn, rm] = op.operands() else { return Err(()) };
        let rd = gpr_result(op.result_types(), false, itn)?;
        let t = Self {
            rn,
            rm,
            rd,
            lsb: u8::try_from(op.int_attr(itn, "lsb").ok_or(())?).map_err(|_| ())?,
        };
        t.check().map_err(|_| ())?;
        Ok(t)
    }
}

impl<'a> IRParse<'a> for Extr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 2, &["lsb"])?;
        let Ok(rd) = gpr_result(&results, false, ssa.interners()) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        let Ok(lsb) = u8::try_from(attrs[0]) else { return p.err("lsb 超出位宽") };
        let t = Self {
            rn: operands[0],
            rm: operands[1],
            rd,
            lsb,
        };
        if let Err(e) = t.check() {
            return p.err(e);
        }
        Ok(t)
    }
}

impl IRPrint for Extr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &[self.rn, self.rm], &[("lsb", self.lsb.into())], &[Type::from(self.rd)])
    }
}

impl<'a> AsmParse<'a> for Extr {
    const MNEMONICS: &'static [&'static str] = &["extr", "ror"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        if m != "extr" && m != "ror" {
            return p.err("不是 extr");
        }
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rm = if m == "extr" {
            let rm = asm_gpr(p, R31::Zr)?;
            p.expect(",")?;
            rm
        } else {
            rn
        };
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        let lsb = p.imm()?;
        if !(0..i64::from(bits(rd.wide))).contains(&lsb) {
            return p.err("lsb 超出位宽");
        }
        p.end_line()?;
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        let mv = if m == "ror" { n } else { p.read_reg(ssa, rm.unit(R31::Zr), rm.into()) };
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Self { rn: n, rm: mv, rd, lsb: lsb as u8 })
    }
}

impl AsmPrint for Extr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(ssa)?;
        let d = name(self.rd, R31::Zr, OP)?;
        let n = name(rn, R31::Zr, OP)?;
        Ok(if rn.num == rm.num {
            format!("ror {d}, {n}, #{}", self.lsb)
        } else {
            format!("extr {d}, {n}, {}, #{}", name(rm, R31::Zr, OP)?, self.lsb)
        })
    }
}

impl<'a> MCParse<'a> for Extr {
    const MATCH: &'static [(u64, u64)] = &[(MASK as u64, BITS as u64)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != BITS {
            return p.err("不是 extr 的编码");
        }
        let wide = word >> 31 != 0;
        if (word >> 22) & 1 != wide as u32 {
            return p.err("N 必须等于 sf");
        }
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn, rm) = (reg(word), reg(word >> 5), reg(word >> 16));
        let t = Self {
            rd,
            lsb: ((word >> 10) & 0x3F) as u8,
            ..Self::default()
        };
        if let Err(e) = t.check() {
            return p.err(e);
        }
        p.advance(4);
        let n = p.read_reg(ssa, rn.unit(R31::Zr), rn.into());
        let mv = p.read_reg(ssa, rm.unit(R31::Zr), rm.into());
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Self { rn: n, rm: mv, ..t })
    }
}

impl MCPrint for Extr {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (rn, rm) = self.sources(ssa)?;
        let sf = self.rd.wide as u32;
        let word = sf << 31 | BITS | sf << 22 | phys(rm, OP)? << 16 | u32::from(self.lsb) << 10 | phys(rn, OP)? << 5 | phys(self.rd, OP)?;
        out.u32_le(word);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Extr>(&[("extr x4, x5, x6, #12", 0x93C6_30A4), ("ror w7, w8, #3", 0x1388_0D07), ("extr w9, w10, w11, #0", 0x138B_0149)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Extr>(&["extr w0, w1, w2, #32", "extr x0, x1, w2, #1", "ror x0, x1, x2", "ror x0, x1, #64"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Extr {}
impl crate::MemAccess for Extr {}
