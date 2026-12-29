//! `aarch64.fallthrough`：落到布局上的下一块（伪 op，0 字节，汇编里不出现）。
//!
//! 编码与共用实现见 `branch.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, Interners, Op, Operation, StaticSingleAssignment, Traits, ValueId};

use super::branch::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, McCursor, McOut, MCParse, MCPrint, ParseError, Printer, PrintError};

/// 落空
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fallthrough {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

const FORM: Form = Form { op: "aarch64.fallthrough", kind: Kind::Fallthrough };

impl From<Fields> for Fallthrough {
    fn from(f: Fields) -> Self {
        Self { dest: f.dest, dest_args: f.dest_args }
    }
}

impl Fallthrough {
    fn fields(&self) -> Fields {
        Fields { dest: self.dest, dest_args: self.dest_args.clone(), ..Fields::default() }
    }
}

impl Op for Fallthrough {
    const NAME: &str = "fallthrough";
    const DIALECT: &str = "aarch64";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR, Traits::NO_MEMORY_EFFECT];

    fn to_op(&self, itn: &Interners) -> Operation {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation, itn: &Interners) -> Option<Self> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fallthrough {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fallthrough {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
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

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Fallthrough {}
impl crate::MemAccess for Fallthrough {}
