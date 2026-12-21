//! `riscv.flt_h`：FLT.H（Zfh 扩展），`flt.h rd, rs1, rs2`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FLT.H：半精度比较小于则置 1
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FltH {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 结果 rd 的通用寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.flt_h", mnemonic: "flt.h", bits: 0xA400_1053, srcs: 2, src_fp: true, rm: None, alias: Alias::Swap("fgt.h") };

impl From<Fields<Gpr>> for FltH {
    fn from(f: Fields<Gpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rd: f.rd }
    }
}

impl FltH {
    fn fields(&self) -> Fields<Gpr> {
        Fields { rs: [self.rs1, self.rs2, ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FltH {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "flt_h";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FltH {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FltH {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FltH {
    const MNEMONICS: &'static [&'static str] = &["flt.h", "fgt.h"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FltH {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FltH {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FltH {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FltH>(&[
            ("flt.h a0, fa1, fa2", 0xA4C5_9553),
            ("flt.h zero, ft0, ft1", 0xA410_1053),
            ("flt.h a0, fa2, fa1", 0xA4B6_1553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FltH>(&["flt.h fa0, fa1, fa2", "flt.h a0, a1, fa2"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FltH {}
impl crate::MemAccess for FltH {}
