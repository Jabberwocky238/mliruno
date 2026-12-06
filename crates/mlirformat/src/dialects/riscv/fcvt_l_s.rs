//! `riscv.fcvt_l_s`：FCVT.L.S，`fcvt.l.s rd, rs1, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVT.L.S：单精度转64 位有符号整数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcvtLS {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    pub rd: Gpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fcvt_l_s", mnemonic: "fcvt.l.s", bits: 0xC020_0053, srcs: 1, src_fp: true, rm: Some(7), alias: Alias::None };

impl From<Fields<Gpr>> for FcvtLS {
    fn from(f: Fields<Gpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd, rm: f.rm }
    }
}

impl FcvtLS {
    fn fields(&self) -> Fields<Gpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FcvtLS {
    const NAME: &str = "fcvt_l_s";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FcvtLS {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcvtLS {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcvtLS {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcvtLS {
    const MNEMONICS: &'static [&'static str] = &["fcvt.l.s"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcvtLS {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcvtLS {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcvtLS {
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
        check_asm_mc::<FcvtLS>(&[
            ("fcvt.l.s a0, fa0", 0xC025_7553),
            ("fcvt.l.s a0, fa0, rtz", 0xC025_1553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtLS>(&["fcvt.l.s fa0, fa0"]);
    }
}
