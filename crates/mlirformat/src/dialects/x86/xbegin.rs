//! `x86.xbegin`：XBEGIN：开始事务，中止时转到目标。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, ValueId};

use super::jump::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// XBEGIN：开始事务，中止时转到目标
#[mlir::op(
    "x86.xbegin",
    generic_only,
    mcfmt = "C7 F8 cd",
    op_en = "D",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Xbegin {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "x86.xbegin", kind: Kind::Xbegin, short: false };

impl From<Fields> for Xbegin {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args, ..Self::default() }
    }
}

impl Xbegin {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Xbegin {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Xbegin {
    const MNEMONICS: &'static [&'static str] = &["xbegin"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Xbegin {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, pr)
    }
}

