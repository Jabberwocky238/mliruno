//! `riscv.srliw`：SRLIW，`srliw rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::shift::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SRLIW：低 32 位逻辑右移立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Srliw {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 移位量
    pub shamt: u8,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.srliw", mnemonic: "srliw", funct3: 5, arith: false, word: true, rvc: &[] };

impl From<Fields> for Srliw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, shamt: f.shamt, c: f.c }
    }
}

impl Srliw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, shamt: self.shamt, c: self.c }
    }
}

impl<'a> Op<'a> for Srliw {
    const NAME: &str = "srliw";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Srliw {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Srliw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Srliw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Srliw {
    const MNEMONICS: &'static [&'static str] = &["srliw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Srliw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Srliw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Srliw {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Srliw>(&[
            ("srliw a0, a1, 0", 0x0005_D51B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Srliw>(&["srliw a0, a1, 32", "srliw a0, a1, -1"]);
    }
}
