//! `aarch64.prfm_lit`：PRFM (literal)，`prfm <prfop>, <label>`。
//!
//! 编码与共用实现见 `ldlit.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::ldlit::{Fields, Form};
use super::ldlit::Kind;
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// PRFM (literal)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrfmLit {
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.prfm_lit", mnemonic: "prfm", kind: Kind::Prfm };

impl From<Fields> for PrfmLit {
    fn from(f: Fields) -> Self {
        Self { prfop: f.prfop, target: f.target }
    }
}

impl PrfmLit {
    fn fields(&self) -> Fields {
        Fields { prfop: self.prfop, target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for PrfmLit {
    const NAME: &str = "prfm_lit";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for PrfmLit {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for PrfmLit {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for PrfmLit {
    const MNEMONICS: &'static [&'static str] = &["prfm"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for PrfmLit {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for PrfmLit {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for PrfmLit {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<PrfmLit>(&[
            ("prfm pldl1keep, #12", 0xD800_0060),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<PrfmLit>(&["prfm #32, #12"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for PrfmLit {}
impl crate::MemAccess for PrfmLit {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::prefetch())
    }
}
