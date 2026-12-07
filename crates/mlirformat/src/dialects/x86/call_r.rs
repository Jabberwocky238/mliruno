//! `x86.call_r`：CALL（寄存器）：间接调用，`call r64`。
//!
//! 编码与共用实现见 `ctrl.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

#[allow(unused_imports)]
use super::reg::Gpr;
use super::ctrl::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CALL：间接调用
#[mlir::op(
    "x86.call_r",
    generic_only,
    mcfmt = "64: FF /2",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct CallR {
    /// 目标地址寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
}

const FORM: Form = Form { op: "x86.call_r", kind: Kind::CallR };

impl From<Fields> for CallR {
    fn from(f: Fields) -> Self {
        Self { src: f.src, ..Self::default() }
    }
}

impl CallR {
    fn fields(&self) -> Fields {
        Fields { src: self.src, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for CallR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for CallR {
    const MNEMONICS: &'static [&'static str] = &["call"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CallR {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<CallR>(&[
            ("call rax", &[0xFF, 0xD0]),
            ("call r11", &[0x41, 0xFF, 0xD3]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CallR>(&["call eax", "call foo"]);
    }
}
