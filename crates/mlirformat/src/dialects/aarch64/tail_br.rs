//! `aarch64.tail_br`：间接尾调用（同 LLVM AArch64 的 `TCRETURNri` 展开），`br <Xn>`。
//!
//! ```text
//! 1101011 0 0 00 11111 000000 Rn 00000
//! ```
//!
//! - 终结 op：拆掉本函数的栈帧之后跳到 `Xn` 里的地址，被调函数直接返回到本函数的调用者（返回地址已在 x30）。
//! - 跳转寄存器用 x16 / x17（同 LLVM，兼容 BTI：`bti c` 落点接受经 x16 / x17 的 `br`）。
//! - 隐式读：调用参数所在的物理寄存器，以及 x30；没有结果。
//! - 机器码与 `br` 相同；汇编、机器码只打印、不读。
//! - IR 文字：` %n implicit(%a, %lr) : !aarch64.x<16>, !aarch64.x<0>, !aarch64.x<30> -> ()`

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{gpr_read, name, phys};
use super::reg::R31;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 间接尾调用 `br <Xn>`
#[mlir::op(
    "aarch64.tail_br",
    format = "$rn (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` type($rn) (`,` type($implicit_uses)^)? `->` `(` `)`",
    traits(IsTerminator, ReadsAny, WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct TailBr {
    /// 跳转地址（x16 / x17）
    pub rn: ValueId,
    /// 隐式读（调用参数所在的物理寄存器、x30）
    pub implicit_uses: Vec<ValueId>,
}

const OP: &str = "aarch64.tail_br";

impl<'a> AsmParse<'a> for TailBr {
    /// 不从汇编读（`br` 不是本方言其它 op 的助记符，但读回的 `br` 不知道是不是尾调用）
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_br 不从汇编读")
    }
}

impl AsmPrint for TailBr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("br {}", name(gpr_read(ssa, self.rn, true, OP)?, R31::Zr, OP)?))
    }
}

impl<'a> MCParse<'a> for TailBr {
    /// 不从机器码读（同汇编）
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("tail_br 不从机器码读")
    }
}

impl MCPrint for TailBr {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(0xD61F_0000 | phys(gpr_read(ssa, self.rn, true, OP)?, OP)? << 5);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::Reg;
    use crate::dialects::aarch64::reg::Gpr;
    use mlircontext::ControlFlowGraph;
    use super::*;

    /// `br x16` 的编码（llvm-mc -triple=aarch64 -show-encoding：0xD61F0200）
    #[test]
    fn encoding() {
        let ctx = Context::new();
        let mut cfg = ControlFlowGraph::new(&ctx);
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let h_ty = Gpr::x(16).ty(ssa.ctx());
        let rn = ssa.forward(h_ty);
        let mut out = McOut::new();
        TailBr { rn, ..TailBr::default() }.mc_print(&ctx, &ssa, &mut out).unwrap();
        assert_eq!(out.as_bytes(), 0xD61F_0200u32.to_le_bytes());
    }
}
