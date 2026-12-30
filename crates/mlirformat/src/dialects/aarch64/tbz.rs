//! `aarch64.tbz`：TBZ，`tbz <R><t>, #<bit>, <label>`。
//!
//! 编码与共用实现见 `branch.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::branch::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, TestBitRange};

/// TBZ
#[mlir::op(
    "aarch64.tbz",
    format = "$rt `[` `bit` `=` $bit `]` `,` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `,` $fall (`(` $fall_args^ `:` type($fall_args) `)`)? attr-dict `:` type($rt)",
    traits(IsTerminator, NoMemoryEffect, TestBitRange(bit))
)]
#[derive(PartialEq)]
pub struct Tbz {
    /// 测试的寄存器
    pub rt: ValueId,
    /// 测试的位（0..64；≥ 32 时按 x 寄存器）
    pub bit: u8,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "aarch64.tbz", kind: Kind::Tbz(false) };

impl From<Fields> for Tbz {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, bit: f.bit, dest: f.dest, fall: f.fall, ..Self::default() }
    }
}

impl Tbz {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, bit: self.bit, dest: self.dest, fall: self.fall, ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Tbz {
    const MNEMONICS: &'static [&'static str] = &["tbz"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Tbz {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Tbz {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Tbz {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}
