//! `aarch64.prfum`：PRFUM，`prfum <prfop>, [<Xn|SP>{, #simm9}]`。
//!
//! 编码与共用实现见 `prefetch.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::prefetch::{Fields, Form};
use super::prefetch::Mode;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// PRFUM
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Prfum {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 字节偏移（-256..256）
    pub offset: i64,
}

const FORM: Form = Form { op: "aarch64.prfum", mode: Mode::Unscaled };

impl From<Fields> for Prfum {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, prfop: f.prfop, offset: f.offset }
    }
}

impl Prfum {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, prfop: self.prfop, offset: self.offset, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Prfum {
    const NAME: &str = "prfum";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Prfum {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Prfum {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Prfum {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Prfum {
    const MNEMONICS: &'static [&'static str] = &["prfum", "prfm"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Prfum {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Prfum {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Prfum {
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
        check_asm_mc::<Prfum>(&[
            ("prfum pldl1keep, [x0, #-8]", 0xF89F_8000),
            ("prfum pstl1keep, [x0, #255]", 0xF88F_F010),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Prfum>(&["prfum pldl1keep, [x0, #256]", "prfm pldl1keep, [x0, #8]"]);
    }
}
