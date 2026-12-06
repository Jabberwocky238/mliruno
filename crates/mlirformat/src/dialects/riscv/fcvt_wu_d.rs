//! `riscv.fcvt_wu_d`：FCVT.WU.D，`fcvt.wu.d rd, rs1, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVT.WU.D：双精度转32 位无符号整数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcvtWuD {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    pub rd: Gpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fcvt_wu_d", mnemonic: "fcvt.wu.d", bits: 0xC210_0053, srcs: 1, src_fp: true, rm: Some(7), alias: Alias::None };

impl From<Fields<Gpr>> for FcvtWuD {
    fn from(f: Fields<Gpr>) -> Self {
        Self { rs1: f.rs[0], rd: f.rd, rm: f.rm }
    }
}

impl FcvtWuD {
    fn fields(&self) -> Fields<Gpr> {
        Fields { rs: [self.rs1, ValueId::default(), ValueId::default()], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FcvtWuD {
    const NAME: &str = "fcvt_wu_d";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FcvtWuD {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcvtWuD {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcvtWuD {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcvtWuD {
    const MNEMONICS: &'static [&'static str] = &["fcvt.wu.d"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcvtWuD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcvtWuD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcvtWuD {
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
        check_asm_mc::<FcvtWuD>(&[
            ("fcvt.wu.d a0, fa0", 0xC215_7553),
            ("fcvt.wu.d a0, fa0, rtz", 0xC215_1553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcvtWuD>(&["fcvt.wu.d fa0, fa0"]);
    }
}
