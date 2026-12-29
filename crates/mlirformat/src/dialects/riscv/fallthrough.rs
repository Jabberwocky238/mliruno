//! `riscv.fallthrough`：落到布局上的下一块（伪 op，0 字节，汇编里不出现）。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 落空
#[mlir::op(
    "riscv.fallthrough",
    format = "$dest (`(` $dest_args^ `)`)? attr-dict `:` (type($dest_args)^)? `->` `(` `)`",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Fallthrough {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.fallthrough", kind: Kind::Fallthrough };

impl From<Fields> for Fallthrough {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args, ..Self::default() }
    }
}

impl Fallthrough {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Fallthrough {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fallthrough {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Fallthrough {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fallthrough {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}