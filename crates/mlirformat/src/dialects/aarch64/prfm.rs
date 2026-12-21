//! `aarch64.prfm`：PRFM (immediate)，`prfm <prfop>, [<Xn|SP>{, #imm}]`（偏移为 8 的倍数，0..32760）。
//!
//! 编码与共用实现见 `prefetch.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::prefetch::{Fields, Form};
use super::symbol::Lo12;
use super::prefetch::Mode;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// PRFM (immediate)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prfm {
    /// 基址 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 字节偏移，或 `:lo12:` 符号
    pub offset: Lo12,
    /// 偏移也能缩放时强制用不缩放编码（`prfum`）
    pub unscaled: bool,
}

const FORM: Form = Form { op: "aarch64.prfm", mode: Mode::Offset };

impl From<Fields> for Prfm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, prfop: f.prfop, offset: f.offset, unscaled: f.unscaled }
    }
}

impl Prfm {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, prfop: self.prfop, offset: self.offset.clone(), unscaled: self.unscaled, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Prfm {
    const NAME: &str = "prfm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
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
    const MNEMONICS: &'static [&'static str] = &["prfm", "prfum"];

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
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Prfm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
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
            ("prfum pldl1keep, [x0, #-8]", 0xF89F_8000),
            ("prfum pstl1keep, [x0, #255]", 0xF88F_F010),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Prfm>(&["prfm pldl1keep, [x0, #-257]", "prfum pldl1keep, [x0, #256]", "prfum pldl1keep, [x0, :lo12:foo]", "prfm #32, [x0]", "prfm foo, [x0]", "prfm pldl1keep, [w0]"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Prfm {}
impl crate::MemAccess for Prfm {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::prefetch())
    }
}
