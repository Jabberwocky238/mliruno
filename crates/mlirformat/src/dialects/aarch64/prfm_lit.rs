//! `aarch64.prfm_lit`：PRFM (literal)，`prfm <prfop>, <label>`。
//!
//! 编码与共用实现见 `ldlit.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::common::{Checked, Encodable};
use super::ldlit::{Fields, Form, Kind};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// PRFM (literal)
#[mlir::op(
    "aarch64.prfm_lit",
    format = "$target ` ` `[` `prfop` `=` $prfop `]` attr-dict `:` `->` `(` `)`",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct PrfmLit {
    /// 预取操作（0..32）
    pub prfop: u8,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.prfm_lit", mnemonic: "prfm", kind: Kind::Prfm };

impl From<Fields> for PrfmLit {
    fn from(f: Fields) -> Self {
        Self { prfop: f.prfop, target: f.target, ..Self::default() }
    }
}

impl PrfmLit {
    fn fields(&self) -> Fields {
        Fields { prfop: self.prfop, target: self.target.clone(), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<PrfmLit>;

impl Checked for PrfmLit {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for PrfmLit {
    const MNEMONICS: &'static [&'static str] = &["prfm"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for PrfmLit {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for PrfmLit {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for PrfmLit {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
impl crate::MemAccess for PrfmLit {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::prefetch())
    }
}
