//! `aarch64.ldrsw_lit`：LDRSW (literal)，`ldrsw <Xt>, <label>`。
//!
//! 编码与共用实现见 `ldlit.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::ldlit::{Fields, Form, Kind};
use super::symbol::PcRel;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// LDRSW (literal)
#[mlir::op(
    "aarch64.ldrsw_lit",
    format = "$target attr-dict `:` `->` type($rt)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct LdrswLit {
    /// 结果 Rt 的寄存器（x，编号 31 为零寄存器）
    #[dtype]
    pub rt: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.ldrsw_lit", mnemonic: "ldrsw", kind: Kind::Ldrsw };

impl From<Fields> for LdrswLit {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, target: f.target, ..Self::default() }
    }
}

impl LdrswLit {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, target: self.target.clone(), ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<LdrswLit>;

impl Checked for LdrswLit {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for LdrswLit {
    const MNEMONICS: &'static [&'static str] = &["ldrsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LdrswLit {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for LdrswLit {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LdrswLit {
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
        check_asm_mc::<LdrswLit>(&[
            ("ldrsw x2, #1048572", 0x987F_FFE2),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LdrswLit>(&["ldrsw w2, #8"]);
    }
}
impl crate::MemAccess for LdrswLit {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::read_any())
    }
}
