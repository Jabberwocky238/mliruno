//! `aarch64.fallthrough`：落到布局上的下一块（伪 op，0 字节，汇编里不出现），只承载边与块参数。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, StaticSingleAssignment, ValueId};

use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 落空
#[mlir::op(
    "aarch64.fallthrough",
    format = "$dest (`(` $dest_args^ `)`)? attr-dict `:` (type($dest_args)^)? `->` `(` `)`",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fallthrough {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}

impl<'a> AsmParse<'a> for Fallthrough {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.fallthrough 不出现在汇编里")
    }
}

impl AsmPrint for Fallthrough {
    /// 汇编里不出现
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(String::new())
    }
}

impl<'a> MCParse<'a> for Fallthrough {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.fallthrough 没有编码")
    }
}

impl MCPrint for Fallthrough {
    /// 0 字节
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.falls_to(self.dest);
        Ok(())
    }
}
