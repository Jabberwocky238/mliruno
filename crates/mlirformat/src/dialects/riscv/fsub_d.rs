//! `riscv.fsub_d`：FSUB.D，`fsub.d rd, rs1, rs2, rm`。
//!
//! 编码与共用实现见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::frtype::{Alias, Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSUB.D：双精度减
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FsubD {
    /// 源 rs1（浮点寄存器）
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 舍入模式（0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；缺省 dyn）
    pub rm: u8,
}

const FORM: Form = Form { op: "riscv.fsub_d", mnemonic: "fsub.d", bits: 0x0A00_0053, srcs: 2, src_fp: true, rm: Some(7), alias: Alias::None };

impl From<Fields<Fpr>> for FsubD {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs[0], rs2: f.rs[1], rd: f.rd, rm: f.rm }
    }
}

impl FsubD {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs: [self.rs1, self.rs2, ValueId::default()], rd: self.rd, rm: self.rm }
    }
}

impl<'a> Op<'a> for FsubD {
    const NAME: &str = "fsub_d";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FsubD {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FsubD {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FsubD {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FsubD {
    const MNEMONICS: &'static [&'static str] = &["fsub.d"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FsubD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FsubD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FsubD {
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
        check_asm_mc::<FsubD>(&[
            ("fsub.d fa0, fa1, fa2", 0x0AC5_F553),
            ("fsub.d ft0, ft1, ft2, rne", 0x0A20_8053),
            ("fsub.d fs0, fs1, fs2, rtz", 0x0B24_9453),
            ("fsub.d fa0, fa1, fa2, rmm", 0x0AC5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsubD>(&["fsub.d fa0, fa1", "fsub.d fa0, fa1, a2", "fsub.d fa0, fa1, fa2, xyz"]);
    }
}
