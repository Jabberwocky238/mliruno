//! `riscv.fsgnjx_d`：FSGNJX.D，`fsgnjx.d rd, rs1, rs2`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSGNJX.D：双精度符号注入（符号异或 rs2 的符号）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FsgnjxD {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
}

const FORM: Form = Form { op: "riscv.fsgnjx_d", mnemonic: "fsgnjx.d", bits: 0x2200_2053, srcs: 2, src_fp: true, rm: None, alias: Alias::Same("fabs.d") };

impl From<Fields<Fpr>> for FsgnjxD {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rd: f.rd }
    }
}

impl FsgnjxD {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, self.rs2, ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FsgnjxD {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fsgnjx_d";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FsgnjxD {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FsgnjxD {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FsgnjxD {
    const MNEMONICS: &'static [&'static str] = &["fsgnjx.d", "fabs.d"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FsgnjxD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FsgnjxD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FsgnjxD {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FsgnjxD>(&[
            ("fsgnjx.d fa0, fa1, fa2", 0x22C5_A553),
            ("fabs.d fa0, fa1", 0x22B5_A553),
            ("fabs.d ft3, ft4", 0x2242_21D3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsgnjxD>(&["fsgnjx.d fa0, fa1, fa2, rtz", "fabs.d fa0, fa1, fa2"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FsgnjxD {}
impl crate::MemAccess for FsgnjxD {}
