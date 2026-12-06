//! `riscv.fnmadd_s`：FNMADD.S，`fnmadd.s rd, rs1, rs2, rs3, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FNMADD.S：单精度乘加（−rs1×rs2−rs3，只舍入一次）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FnmaddS {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 源 rs3（浮点寄存器）
    pub rs3: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fnmadd_s", mnemonic: "fnmadd.s", bits: 0x0000_004F, srcs: 3, src_fp: true, rm: Some(7), alias: Alias::None };

impl From<Fields<Fpr>> for FnmaddS {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rs3: f.rs[2], rd: f.rd, rm: f.rm }
    }
}

impl FnmaddS {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, self.rs2, self.rs3], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FnmaddS {
    const NAME: &str = "fnmadd_s";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FnmaddS {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FnmaddS {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FnmaddS {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FnmaddS {
    const MNEMONICS: &'static [&'static str] = &["fnmadd.s"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FnmaddS {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FnmaddS {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FnmaddS {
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
        check_asm_mc::<FnmaddS>(&[
            ("fnmadd.s fa0, fa1, fa2, fa3", 0x68C5_F54F),
            ("fnmadd.s ft0, ft1, ft2, ft3, rne", 0x1820_804F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FnmaddS>(&["fnmadd.s fa0, fa1, fa2"]);
    }
}
