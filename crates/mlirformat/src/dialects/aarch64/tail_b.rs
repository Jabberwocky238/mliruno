//! `aarch64.tail_b`：尾调用（sibling call，同 LLVM AArch64 的 `TCRETURNdi` 展开），`b <symbol>`。
//!
//! ```text
//! 000101 imm26
//! ```
//!
//! - 终结 op：拆掉本函数的栈帧之后跳到被调函数，被调函数直接返回到本函数的调用者（返回地址已在 x30）。
//! - 目标是符号时字段先填 0，登记 fixup（`Branch26`，ELF 为 `R_AARCH64_JUMP26`）。
//! - 隐式读：调用参数所在的物理寄存器，以及已恢复的 x30；没有结果。
//! - 机器码与块跳转 `b` 相同：反汇编一律读成 `aarch64.b`（这里不登记匹配），汇编只打印、不读。
//! - IR 文字：` @foo implicit(%a, %lr) : !aarch64.x<0>, !aarch64.x<30> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::branch::{BRANCH26, put_rel26};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 尾调用 `b <symbol>`
#[mlir::op(
    "aarch64.tail_b",
    format = "$callee (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` (type($implicit_uses)^)? `->` `(` `)`",
    traits(IsTerminator, ReadsAny, WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct TailB {
    /// 被调函数
    #[attr]
    pub callee: PcRel,
    /// 隐式读（调用参数所在的物理寄存器、x30）
    pub implicit_uses: Vec<ValueId>,
}

const BITS: u32 = 0x1400_0000;

impl<'a> AsmParse<'a> for TailB {
    /// 不从汇编读（`b <label>` 归 `aarch64.b`）
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_b 不从汇编读")
    }
}

impl AsmPrint for TailB {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("b {}", self.callee.asm()))
    }
}

impl<'a> MCParse<'a> for TailB {
    /// 不从机器码读（编码同 `aarch64.b`）
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_b 不从机器码读")
    }
}

impl MCPrint for TailB {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        put_rel26(out, BITS, BRANCH26, &self.callee)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Target;
    use mlircontext::ControlFlowGraph;

    /// 目标是符号：`b` 的编码、字段为 0，登记 Branch26（ELF 为 JUMP26）
    #[test]
    fn symbol_fixup() {
        use crate::dialects::aarch64::symbol::Symbol;

        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let mut out = McOut::new();
        TailB { callee: PcRel::Symbol(Symbol { name: "foo".into(), addend: 0 }), ..TailB::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), BITS.to_le_bytes());
        assert_eq!(out.fixups()[0].target, Target::Symbol("foo".into()));
        assert_eq!(out.fixups()[0].kind, BRANCH26);
    }
}
