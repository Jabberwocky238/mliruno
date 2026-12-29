//! `riscv.c_bcond`：压缩的条件跳转 `c.beqz` / `c.bnez`（16 位，±256B，与 0 比较；方言须开 C 扩展），条件为属性 `cond`。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::ZeroCond;

/// 压缩的条件跳转
#[mlir::op(
    "riscv.c_bcond",
    format = "$rs1 ` ` `[` `cond` `=` $cond `]` $dest (`(` $dest_args^ `)`)? `,` $fall (`(` $fall_args^ `)`)? attr-dict `:` type($rs1) (`,` type($dest_args)^)? (`,` type($fall_args)^)? `->` `(` `)`",
    traits(IsTerminator, ZeroCond(cond))
)]
#[derive(PartialEq)]
pub struct CBcond {
    /// 与 0 比较的 rs1（须为 x8..x15）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 条件：0 eq（`c.beqz`），1 ne（`c.bnez`）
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

const FORM: Form = Form { op: "riscv.c_bcond", kind: Kind::CBcond };

impl From<Fields> for CBcond {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, cond: f.cond, dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args, ..Self::default() }
    }
}

impl CBcond {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, cond: self.cond, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for CBcond {
    const MNEMONICS: &'static [&'static str] = &["c.beqz", "c.bnez"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CBcond {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for CBcond {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CBcond {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}