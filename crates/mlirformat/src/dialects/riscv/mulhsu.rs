//! `riscv.mulhsu`：MULHSU，`mulhsu rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::rtype::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MULHSU：有符号 × 无符号乘的高 XLEN 位
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mulhsu {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 源寄存器 rs2
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.mulhsu", mnemonic: "mulhsu", aliases: &[], funct7: 0x1, funct3: 2, word: false, rvc: &[] };

impl From<Fields> for Mulhsu {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, rd: f.rd, c: f.c }
    }
}

impl Mulhsu {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, rd: self.rd, c: self.c }
    }
}

impl<'a> Op<'a> for Mulhsu {
    const NAME: &str = "mulhsu";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Mulhsu {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Mulhsu {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Mulhsu {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Mulhsu {
    const MNEMONICS: &'static [&'static str] = &["mulhsu"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Mulhsu {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Mulhsu {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Mulhsu {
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
        check_asm_mc::<Mulhsu>(&[
            ("mulhsu s0, s1, s2", 0x0324_A433),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Mulhsu>(&["mulhsu a0, a1", "mulhsu a0, a1, 3"]);
    }
}
