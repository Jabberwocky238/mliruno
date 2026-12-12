//! `x86.call`：CALL（rel32）：调用符号或已知位移，`call foo`。
//!
//! 编码与共用实现见 `ctrl.rs`。隐式读写（调用参数 / 返回值的物理寄存器）只在 IR 里，读汇编 / 机器码得到空。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Type, ValueId};

use super::symbol::PcRel;
use super::ctrl::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CALL：直接调用
#[mlir::op(
    "x86.call",
    generic_only,
    mcfmt = "E8 cd o32",
    op_en = "D"
)]
#[derive(PartialEq)]
pub struct Call {
    /// 目标：符号（fixup `plt32`）或相对指令末尾的位移
    #[attr]
    pub target: PcRel,
    /// 隐式读（调用参数所在的物理寄存器，同 LLVM MIR 的 `implicit $rdi`）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Type<'static>>,
}

const FORM: Form = Form { op: "x86.call", kind: Kind::Call };

impl From<Fields> for Call {
    fn from(f: Fields) -> Self {
        Self { target: f.target, ..Self::default() }
    }
}

impl Call {
    fn fields(&self) -> Fields {
        Fields { target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Call {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Call {
    const MNEMONICS: &'static [&'static str] = &["call"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Call {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Call>(&["call rax"]);
    }
}
