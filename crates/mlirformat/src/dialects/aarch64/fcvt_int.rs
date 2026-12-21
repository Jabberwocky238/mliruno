//! `aarch64.fcvt_int`：FCVT[NPMZA][SU]，浮点转整数，`fcvt<舍入><s|u> <Rd>, <Rn>`；舍入方式与有无符号是参数。
//!
//! 编码与共用实现见 `fpint.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::fpint::{Fields, Form};
use super::reg::FpSize;
use super::common::Round;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVT[NPMZA][SU]：浮点转整数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcvtInt {
    /// 源 Rn（浮点寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 源的宽度（h / s / d）
    pub from: FpSize,
    /// 舍入方式（只有 n / p / m / z / a）
    pub round: Round,
    /// 结果是有符号整数
    pub signed: bool,
}

const FORM: Form = Form { op: "aarch64.fcvt_int", fmov: false };

impl From<Fields> for FcvtInt {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from, round: f.round, signed: f.signed }
    }
}

impl FcvtInt {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from, round: self.round, signed: self.signed }
    }
}

impl<'a> Op<'a> for FcvtInt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fcvt_int";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcvtInt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcvtInt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcvtInt {
    const MNEMONICS: &'static [&'static str] = &["fcvtns", "fcvtnu", "fcvtps", "fcvtpu", "fcvtms", "fcvtmu", "fcvtzs", "fcvtzu", "fcvtas", "fcvtau"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcvtInt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcvtInt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1), FORM.pattern(2), FORM.pattern(3), FORM.pattern(4), FORM.pattern(5), FORM.pattern(6), FORM.pattern(7), FORM.pattern(8), FORM.pattern(9)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcvtInt {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtInt>(&[
            ("fcvtns w0, s1", 0x1E20_0020),
            ("fcvtns x0, h1", 0x9EE0_0020),
            ("fcvtnu x0, d1", 0x9E61_0020),
            ("fcvtnu w3, s4", 0x1E21_0083),
            ("fcvtps w0, d1", 0x1E68_0020),
            ("fcvtps x2, s3", 0x9E28_0062),
            ("fcvtpu w0, d1", 0x1E69_0020),
            ("fcvtpu x0, h1", 0x9EE9_0020),
            ("fcvtms x0, d1", 0x9E70_0020),
            ("fcvtms w0, h1", 0x1EF0_0020),
            ("fcvtmu w0, s1", 0x1E31_0020),
            ("fcvtmu x0, d1", 0x9E71_0020),
            ("fcvtzs w0, d1", 0x1E78_0020),
            ("fcvtzs x0, s1", 0x9E38_0020),
            ("fcvtzs wzr, h1", 0x1EF8_003F),
            ("fcvtzu x0, d1", 0x9E79_0020),
            ("fcvtzu w0, s31", 0x1E39_03E0),
            ("fcvtas x0, d1", 0x9E64_0020),
            ("fcvtas w0, s1", 0x1E24_0020),
            ("fcvtau w0, h1", 0x1EE5_0020),
            ("fcvtau x0, d1", 0x9E65_0020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtInt>(&["fcvtxs x0, d1", "fcvtzz x0, d1", "fcvtzs x0, q1", "fcvtzs sp, d1", "fcvtz x0, d1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FcvtInt {}
impl crate::MemAccess for FcvtInt {}
