//! `riscv.fsgnjn_q`：FSGNJN.Q（Q 扩展），`fsgnjn.q rd, rs1, rs2`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSGNJN.Q：四精度符号注入（取 rs2 相反的符号）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FsgnjnQ {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
}

const FORM: Form = Form { op: "riscv.fsgnjn_q", mnemonic: "fsgnjn.q", bits: 0x2600_1053, srcs: 2, src_fp: true, rm: None, alias: Alias::Same("fneg.q") };

impl From<Fields<Fpr>> for FsgnjnQ {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rd: f.rd }
    }
}

impl FsgnjnQ {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, self.rs2, ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FsgnjnQ {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fsgnjn_q";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FsgnjnQ {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FsgnjnQ {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FsgnjnQ {
    const MNEMONICS: &'static [&'static str] = &["fsgnjn.q", "fneg.q"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FsgnjnQ {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FsgnjnQ {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FsgnjnQ {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FsgnjnQ>(&[
            ("fsgnjn.q fa0, fa1, fa2", 0x26C5_9553),
            ("fneg.q fa0, fa1", 0x26B5_9553),
            ("fneg.q ft3, ft4", 0x2642_11D3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsgnjnQ>(&["fsgnjn.q fa0, fa1, fa2, rtz", "fneg.q fa0, fa1, fa2"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FsgnjnQ {}
impl crate::MemAccess for FsgnjnQ {}
