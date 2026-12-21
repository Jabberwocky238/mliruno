//! `x86.call`：CALL（rel32）：调用符号或已知位移，`call foo`。
//!
//! 编码见 `mcfmt`，汇编读写与字段 ↔ 操作数的转换在本文件。隐式读写（调用参数 / 返回值的物理寄存器）只在 IR 里，读汇编 / 机器码得到空。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Context, Ty, ValueId};

use super::symbol::PcRel;
use super::common::at_gpr;
use super::sdm::{Arg, Args, Decoded, Rel, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CALL：直接调用
#[mlir::op(
    "x86.call",
    generic_only,
    mcfmt = "E8 cd o32",
    op_en = "D"
)]
#[derive(PartialEq)]
pub struct Call {
    /// 目标：符号（fixup `plt32`）或相对指令末尾的位移
    #[attr]
    pub target: PcRel,
    /// 隐式读（调用参数所在的物理寄存器，同 LLVM MIR 的 `implicit $rdi`）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}

impl<'a> SdmOp<'a> for Call {
    fn sdm_args(&self, _ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let target = match &self.target {
            PcRel::Symbol(s) => Rel::Symbol(s.clone()),
            PcRel::Offset(o) => Rel::Offset(*o),
        };
        Ok(Args { size: 0, ops: vec![Arg::Rel(target)], ..Args::default() })
    }

    /// 由解码结果建：目标是已知位移
    fn from_sdm(d: Decoded, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        match d.ops.as_slice() {
            [Arg::Rel(Rel::Offset(o))] => Ok(Self { target: PcRel::Offset(*o), ..Self::default() }),
            _ => p.err(format!("不是 x86.call 的编码")),
        }
    }
}

impl<'a> AsmParse<'a> for Call {
    const MNEMONICS: &'static [&'static str] = &["call"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "call" {
            return p.err(format!("不是 x86.call"));
        }
        if at_gpr(p) {
            return p.err("寄存器目标是 call_r");
        }
        let target = PcRel::asm_parse(p)?;
        if let PcRel::Offset(o) = target
            && i32::try_from(o).is_err()
        {
            return p.err("位移超出 32 位");
        }
        p.end_line()?;
        Ok(Self { target, ..Self::default() })
    }
}

impl AsmPrint for Call {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("call {}", self.target.asm()))
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Call>(&["call rax"]);
    }
}
