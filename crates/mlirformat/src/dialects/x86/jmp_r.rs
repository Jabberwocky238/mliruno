//! `x86.jmp_r`：JMP（寄存器）：间接跳转，终结 op，`jmp r64`。
//!
//! 编码与共用实现见 `ctrl.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

#[allow(unused_imports)]
use super::reg::Gpr;
use super::ctrl::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// JMP：间接跳转
#[mlir::op(
    "x86.jmp_r",
    generic_only,
    mcfmt = "64: FF /4",
    op_en = "M",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpR {
    /// 目标地址寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
}

const FORM: Form = Form { op: "x86.jmp_r", kind: Kind::JmpR };

impl From<Fields> for JmpR {
    fn from(f: Fields) -> Self {
        Self { src: f.src, ..Self::default() }
    }
}

impl JmpR {
    fn fields(&self) -> Fields {
        Fields { src: self.src, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for JmpR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for JmpR {
    const MNEMONICS: &'static [&'static str] = &["jmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for JmpR {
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
        check_asm_mc::<JmpR>(&[
            ("jmp rax", &[0xFF, 0xE0]),
            ("jmp r15", &[0x41, 0xFF, 0xE7]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<JmpR>(&["jmp eax"]);
    }
}
