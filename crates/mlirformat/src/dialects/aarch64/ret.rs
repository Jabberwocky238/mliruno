//! `aarch64.ret`：RET，`ret {<Xn>}`（默认 x30）。
//!
//! - IR 文字：` %lr implicit(%r0) : !aarch64.x<30>, !aarch64.x<0>`（没有隐式读时省掉 `implicit(..)`）

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::branch_reg::{Fields, Form};
use super::reg::GprX;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// RET
#[mlir::op(
    "aarch64.ret",
    format = "$rn (`implicit` `(` $implicit^ `)`)? attr-dict `:` type($rn) (`,` type($implicit)^)?",
    mcfmt = "1101011 0 0 10 11111 000000 rn:5 00000",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Ret {
    /// 返回地址
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 隐式读（返回值所在的物理寄存器，同 LLVM MIR 的 `implicit $x0`）；汇编不打印，读汇编 / 机器码得到空
    pub implicit: Vec<ValueId>,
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

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ret {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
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
