//! `riscv.fdiv_s`：FDIV.S，`fdiv.s rd, rs1, rs2, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FDIV.S：单精度除
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FdivS {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fdiv_s", mnemonic: "fdiv.s", bits: 0x1800_0053, srcs: 2, src_fp: true, rm: Some(7), alias: Alias::None };

impl From<Fields<Fpr>> for FdivS {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rd: f.rd, rm: f.rm }
    }
}

impl FdivS {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, self.rs2, ValueId::default()], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FdivS {
    const NAME: &str = "fdiv_s";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FdivS {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FdivS {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FdivS {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FdivS {
    const MNEMONICS: &'static [&'static str] = &["fdiv.s"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FdivS {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FdivS {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FdivS {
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
        check_asm_mc::<FdivS>(&[
            ("fdiv.s fa0, fa1, fa2", 0x18C5_F553),
            ("fdiv.s ft0, ft1, ft2, rne", 0x1820_8053),
            ("fdiv.s fs0, fs1, fs2, rtz", 0x1924_9453),
            ("fdiv.s fa0, fa1, fa2, rmm", 0x18C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FdivS>(&["fdiv.s fa0, fa1", "fdiv.s fa0, fa1, a2", "fdiv.s fa0, fa1, fa2, xyz"]);
    }
}
