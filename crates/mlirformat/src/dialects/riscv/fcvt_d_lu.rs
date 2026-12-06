//! `riscv.fcvt_d_lu`：FCVT.D.LU，`fcvt.d.lu rd, rs1, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVT.D.LU：64 位无符号整数转双精度
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcvtDLu {
    /// 源 rs1（通用寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fcvt_d_lu", mnemonic: "fcvt.d.lu", bits: 0xD230_0053, srcs: 1, src_fp: false, rm: Some(7), alias: Alias::None };

impl From<Fields<Fpr>> for FcvtDLu {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd, rm: f.rm }
    }
}

impl FcvtDLu {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FcvtDLu {
    const NAME: &str = "fcvt_d_lu";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FcvtDLu {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcvtDLu {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcvtDLu {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcvtDLu {
    const MNEMONICS: &'static [&'static str] = &["fcvt.d.lu"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcvtDLu {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcvtDLu {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcvtDLu {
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
        check_asm_mc::<FcvtDLu>(&[
            ("fcvt.d.lu fa0, a0", 0xD235_7553),
            ("fcvt.d.lu fa0, a0, rup", 0xD235_3553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtDLu>(&["fcvt.d.lu fa0, fa0"]);
    }
}
