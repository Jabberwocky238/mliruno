//! `x86.jcc_rel32`：J<cc>（4 字节位移）：条件跳转，条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Op, Operation, OperationState, Traits, ValueId};

use super::jump::{Fields, Form, JCC_MNEMONICS, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// J<cc>：条件跳转（rel32）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JccRel32 {
    /// 读的条件标志
    pub flags: ValueId,
    /// 条件码（0..16：o no b ae e ne be a s ns p np l ge le g）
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
        Self { flags: f.flags, cond: f.cond, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args }
    }
}

impl JccRel32 {
    fn fields(&self) -> Fields {
        Fields { flags: self.flags, cond: self.cond, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone() }
    }
}

impl<'a> Op<'a> for JccRel32 {
    const NAME: &str = "jcc_rel32";
    const DIALECT: &str = "x86";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for JccRel32 {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for JccRel32 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for JccRel32 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for JccRel32 {
    const MNEMONICS: &'static [&'static str] = JCC_MNEMONICS;

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for JccRel32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for JccRel32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for JccRel32 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}
