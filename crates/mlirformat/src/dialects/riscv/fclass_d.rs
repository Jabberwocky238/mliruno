//! `riscv.fclass_d`：FCLASS.D，`fclass.d rd, rs1`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCLASS.D：双精度分类（结果为 10 位掩码）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FclassD {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.fclass_d", mnemonic: "fclass.d", bits: 0xE200_1053, srcs: 1, src_fp: true, rm: None, alias: Alias::None };

impl From<Fields<Gpr>> for FclassD {
    fn from(f: Fields<Gpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd }
    }
}

impl FclassD {
    fn fields(&self) -> Fields<Gpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: 0 }
    }
}

impl<'a> Op<'a> for FclassD {
    const NAME: &str = "fclass_d";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FclassD {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FclassD {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FclassD {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FclassD {
    const MNEMONICS: &'static [&'static str] = &["fclass.d"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FclassD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FclassD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FclassD {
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
        check_asm_mc::<FclassD>(&[
            ("fclass.d a0, fa1", 0xE205_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FclassD>(&["fclass.d fa0, fa1"]);
    }
}
