//! `aarch64.prfm`：PRFM (immediate)，`prfm <prfop>, [<Xn|SP>{, #imm}]`（偏移为 8 的倍数，0..32760）。
//!
//! 编码与共用实现见 `prefetch.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::prefetch::{Fields, Form};
use super::prefetch::Mode;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// PRFM (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Prfm {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 字节偏移
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.prfm", mode: Mode::Uimm };

impl From<Fields> for Prfm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, prfop: f.prfop, offset: f.offset }
    }
}

impl Prfm {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, prfop: self.prfop, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Prfm {
    const NAME: &str = "prfm";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Prfm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Prfm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Prfm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Prfm {
    const MNEMONICS: &'static [&'static str] = &["prfm"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Prfm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Prfm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Prfm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Prfm>(&[
            ("prfm pldl1keep, [x0]", 0xF980_0000),
            ("prfm pldl2strm, [x1, #8]", 0xF980_0423),
            ("prfm pstl3keep, [sp, #32760]", 0xF9BF_FFF4),
            ("prfm plil1strm, [x2]", 0xF980_0049),
            ("prfm pldslckeep, [x3]", 0xF980_0066),
            ("prfm #31, [x3, #16]", 0xF980_087F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Prfm>(&["prfm pldl1keep, [x0, #-8]", "prfm #32, [x0]", "prfm foo, [x0]", "prfm pldl1keep, [w0]"]);
    }
}
