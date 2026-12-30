//! `aarch64.landing_pad`：落地块的入口标记（伪 op，0 字节，汇编里不出现）。展开器跳到这里时异常对象指针在 x0、
//! 选择子在 x1（`__builtin_eh_return_data_regno(0 / 1)`）：寄存器分配里它们是 [`Invoke`](super::Invoke) 的隐式写
//! （同一对寄存器），落地块从那里取，块开头的搬运不会先把它们改掉。
//!
//! 只出现在 [`Invoke`](super::Invoke) 的 `unwind` 块开头。目标文件的调用点表取它所在块的偏移作落地点，
//! 函数的 personality（`personality`）与这个落地点要不要捕获（`catch_all`：`catch null`，Rust 的 `catch_unwind`；否则只是清理）
//! 也记在这里（`llvm.func` 换成 `func.func` 后就没有了）。
//! - IR 文字：` @rust_eh_personality`；捕获时为 ` @rust_eh_personality catch`

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 落地块的入口
#[mlir::op(
    "aarch64.landing_pad",
    format = "$personality (`catch` $catch_all^)? attr-dict",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct LandingPad {
    /// 函数的 personality 例程
    #[attr]
    pub personality: Symbol,
    /// 捕获一切（`catch null`）；否则只是清理
    pub catch_all: bool,
}

impl<'a> AsmParse<'a> for LandingPad {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 不出现在汇编里")
    }
}

impl AsmPrint for LandingPad {
    /// 汇编里不出现
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(String::new())
    }
}

impl<'a> MCParse<'a> for LandingPad {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("aarch64.landing_pad 没有编码")
    }
}

impl MCPrint for LandingPad {
    /// 0 字节
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _out: &mut McOut) -> Result<(), PrintError> {
        Ok(())
    }
}
