//! `riscv.c_j`：压缩的无条件跳转 `c.j L`（16 位，±2KB；方言须开 C 扩展）。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 压缩的无条件跳转
#[mlir::op(
    "riscv.c_j",
    format = "$dest (`(` $dest_args^ `)`)? attr-dict `:` (type($dest_args)^)? `->` `(` `)`",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct CJ {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "riscv.c_j", kind: Kind::CJ };

impl From<Fields> for CJ {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args, ..Self::default() }
    }
}

impl CJ {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for CJ {
    const MNEMONICS: &'static [&'static str] = &["c.j"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CJ {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for CJ {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CJ {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}