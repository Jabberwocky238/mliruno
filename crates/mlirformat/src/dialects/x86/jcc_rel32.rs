//! `x86.jcc_rel32`：J<cc>（4 字节位移）：条件跳转，条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, ValueId};

use super::jump::{Fields, Form, JCC_MNEMONICS, Kind};
#[allow(unused_imports)]
use super::reg::Eflags;
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// J<cc>：条件跳转（rel32）
#[mlir::op(
    "x86.jcc_rel32",
    generic_only,
    mcfmt = "0F 80+cc cd",
    op_en = "D",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JccRel32 {
    /// 读的条件标志
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
    /// 条件码（0..16：o no b ae e ne be a s ns p np l ge le g）
    #[attr]
    pub cond: u8,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "x86.jcc_rel32", kind: Kind::Jcc, short: false };

impl From<Fields> for JccRel32 {
    fn from(f: Fields) -> Self {
        Self { flags: f.flags, cond: f.cond, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args, ..Self::default() }
    }
}

impl JccRel32 {
    fn fields(&self) -> Fields {
        Fields { flags: self.flags, cond: self.cond, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for JccRel32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for JccRel32 {
    const MNEMONICS: &'static [&'static str] = JCC_MNEMONICS;

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for JccRel32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, pr)
    }
}

