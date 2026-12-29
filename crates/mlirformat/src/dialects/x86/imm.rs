//! `x86.imm`：立即数伪 op，`%c = x86.imm 9 : i32`。不是指令：汇编打印成空（不占一行），机器码不出字节。
//!
//! 上游向量 op 里有些立即数是 operand（`x86.avx512.mask.rndscale` 的 `imm`、`rounding`）。寄存器形式里它们须是
//! 常量（编进指令的 imm8 / EVEX.b 与 L'L）；读汇编 / 机器码时由指令顺带建一个本 op 给出这个值，排在指令之前。
//! 编码时也认 `arith.constant`（见 [`const_int`]）。

use alloc::string::String;

use mlircontext::{At, Context, Op, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, Printer};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// 立即数伪 op
#[mlir::op(
    "x86.imm",
    format = "$value attr-dict `:` type($res)",
    traits(ConstantLike, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ImmOp {
    #[attr]
    pub value: i64,
    pub res: Ty,
}

impl<'a> AsmParse<'a> for ImmOp {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.imm 没有汇编写法")
    }
}

impl AsmPrint for ImmOp {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(String::new())
    }
}

impl<'a> MCParse<'a> for ImmOp {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("x86.imm 没有编码")
    }
}

impl MCPrint for ImmOp {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _out: &mut McOut) -> Result<(), PrintError> {
        Ok(())
    }
}

/// 在块 `block` 末尾建一个值为 `value` 的 `i32` 立即数伪 op，给出它的结果（指令随后插在它后面）
pub(super) fn make_i32(ssa: &mut StaticSingleAssignment<'_>, block: mlircontext::BlockId, value: i64) -> ValueId {
    let op = ImmOp { value, res: Ty::I32, ..ImmOp::default() };
    let id = ssa.create(op.to_op(ssa.cfg().interners()));
    ssa.op_mut(id).insert(At::End(block));
    ssa.op(id).results()[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlircontext::ControlFlowGraph;

    #[test]
    fn value() {
        let mut cfg = ControlFlowGraph::new(&mlircontext::Context::new());
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let v = make_i32(&mut ssa, top, 9);
        assert_eq!(crate::ConstQuery::const_int(&ssa, v).and_then(crate::ApInt::as_i64), Some(9));
        let op = ssa.value(v).defining_op().unwrap();
        assert_eq!(ssa.op(op).get::<ImmOp>().map(|o| o.value), Some(9));
    }
}
