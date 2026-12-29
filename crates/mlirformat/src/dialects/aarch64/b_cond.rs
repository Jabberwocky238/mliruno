//! `aarch64.b_cond`：B.cond，`b.<cond> <label>`。

use alloc::string::String;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::branch::{Fields, Form, Kind, B_COND_MNEMONICS};
use alloc::vec::Vec;
use super::branch::COND_BR19;
use super::reg::Nzcv;
use super::common::Cond;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// B.cond
#[mlir::op(
    "aarch64.b_cond",
    format = "$flags `[` `cond` `=` $cond `]` `,` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `,` $fall (`(` $fall_args^ `:` type($fall_args) `)`)? attr-dict `:` type($flags)",
    mcfmt = "01010100 dest[20:2] 0 cond:4 @fixup(COND_BR19)",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct BCond {
    /// 读的条件标志 `!aarch64.nzcv`
    #[dtype(reg = Nzcv)]
    pub flags: ValueId,
    /// 条件（0..16）
    pub cond: Cond,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    pub fall_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "aarch64.b_cond", kind: Kind::BCond };

impl From<Fields> for BCond {
    fn from(f: Fields) -> Self {
        Self { flags: f.flags, cond: Cond(f.cond), dest: f.dest, dest_args: f.dest_args, fall: f.fall, fall_args: f.fall_args, ..Self::default() }
    }
}

impl BCond {
    fn fields(&self) -> Fields {
        Fields { flags: self.flags, cond: self.cond.0, dest: self.dest, dest_args: self.dest_args.clone(), fall: self.fall, fall_args: self.fall_args.clone(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for BCond {
    const MNEMONICS: &'static [&'static str] = B_COND_MNEMONICS;

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for BCond {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}
