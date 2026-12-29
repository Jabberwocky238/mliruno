//! `x86.fallthrough`：落到布局上的下一块（伪 op，0 字节，汇编里不出现）。
//!
//! 编码与共用实现见 `jump.rs`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use super::jump::{Form, JumpInsn, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 落空
#[mlir::op(
    "x86.fallthrough",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Fallthrough {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for Fallthrough {}

impl crate::IRPrint for Fallthrough {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl JumpInsn for Fallthrough {
    const FORM: Form = Form { op: "x86.fallthrough", kind: Kind::Fallthrough, short: false };

    fn dest(&self) -> BlockId {
        self.dest
    }

    fn build(_flags: ValueId, _cond: u8, dest: BlockId, _fall: BlockId) -> Self {
        Self { dest: dest, dest_args: Vec::new(), ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for Fallthrough {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        Self::jump_asm_parse(ssa, p)
    }
}

impl AsmPrint for Fallthrough {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, pr: &AsmPrinter) -> Result<String, PrintError> {
        self.jump_asm_print(ssa, pr)
    }
}

/// 0 字节：只声明落空到 `dest`
impl<'a> MCParse<'a> for Fallthrough {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("fallthrough 没有编码")
    }
}

impl MCPrint for Fallthrough {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.falls_to(self.dest);
        Ok(())
    }
}

