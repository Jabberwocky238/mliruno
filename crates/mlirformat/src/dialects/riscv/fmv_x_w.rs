//! `riscv.fmv_x_w`：FMV.X.W，`fmv.x.w rd, rs1`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMV.X.W：单精度的位原样搬到通用寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmvXW {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.fmv_x_w", mnemonic: "fmv.x.w", bits: 0xE000_0053, srcs: 1, src_fp: true, rm: None, alias: Alias::None };

impl From<Fields<Gpr>> for FmvXW {
    fn from(f: Fields<Gpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd }
    }
}

impl FmvXW {
    fn fields(&self) -> Fields<Gpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FmvXW {
    const NAME: &str = "fmv_x_w";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FmvXW {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FmvXW {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FmvXW {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FmvXW {
    const MNEMONICS: &'static [&'static str] = &["fmv.x.w"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmvXW {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmvXW {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmvXW {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvXW>(&[
            ("fmv.x.w a0, fa0", 0xE005_0553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvXW>(&["fmv.x.w fa0, fa0"]);
    }
}
