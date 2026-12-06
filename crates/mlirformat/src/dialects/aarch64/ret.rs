//! `aarch64.ret`：RET，`ret {<Xn>}`（默认 x30）。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::branch_reg::{Fields, Form};
use super::reg::GprX;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ParseError, PrintError, SsaCfg, mlir};

/// RET
#[mlir::op(
    "aarch64.ret",
    format = "$rn attr-dict `:` type($rn)",
    mcfmt = "1101011 0 0 10 11111 000000 rn:5 00000",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Ret {
    /// 返回地址
    #[dtype(reg = GprX)]
    pub rn: ValueId,
}

const FORM: Form = Form { op: "aarch64.ret", mnemonic: "ret", opc: 2 };

impl From<Fields> for Ret {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, ..Self::default() }
    }
}

impl Ret {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn }
    }
}

impl<'a> AsmParse<'a> for Ret {
    const MNEMONICS: &'static [&'static str] = &["ret"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ret {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ret>(&[("ret", 0xD65F_03C0), ("ret x5", 0xD65F_00A0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ret>(&["ret w5"]);
    }
}
