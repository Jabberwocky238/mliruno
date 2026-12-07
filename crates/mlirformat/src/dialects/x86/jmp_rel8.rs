//! `x86.jmp_rel8`：JMP（1 字节位移）：跳到块，`jmp short L`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, ValueId};

use super::jump::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// JMP：无条件跳到块（rel8）
#[mlir::op(
    "x86.jmp_rel8",
    generic_only,
    mcfmt = "EB cb",
    op_en = "D",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpRel8 {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "x86.jmp_rel8", kind: Kind::Jmp, short: true };

impl From<Fields> for JmpRel8 {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args, ..Self::default() }
    }
}

impl JmpRel8 {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for JmpRel8 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for JmpRel8 {
    const MNEMONICS: &'static [&'static str] = &["jmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for JmpRel8 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, pr)
    }
}

