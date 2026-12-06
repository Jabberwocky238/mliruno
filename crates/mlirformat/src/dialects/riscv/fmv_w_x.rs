//! `riscv.fmv_w_x`：FMV.W.X，`fmv.w.x rd, rs1`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMV.W.X：通用寄存器的位原样搬成单精度
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmvWX {
    /// 源 rs1（通用寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
}

const FORM: Form = Form { op: "riscv.fmv_w_x", mnemonic: "fmv.w.x", bits: 0xF000_0053, srcs: 1, src_fp: false, rm: None, alias: Alias::None };

impl From<Fields<Fpr>> for FmvWX {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd }
    }
}

impl FmvWX {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FmvWX {
    const NAME: &str = "fmv_w_x";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FmvWX {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FmvWX {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FmvWX {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FmvWX {
    const MNEMONICS: &'static [&'static str] = &["fmv.w.x"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmvWX {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmvWX {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmvWX {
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
        check_asm_mc::<FmvWX>(&[
            ("fmv.w.x fa0, a0", 0xF005_0553),
            ("fmv.w.x ft0, zero", 0xF000_0053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvWX>(&["fmv.w.x fa0, fa0"]);
    }
}
