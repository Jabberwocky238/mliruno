//! `riscv.slli`：SLLI，`slli rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::shift::{Fields, Form};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SLLI：逻辑左移立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slli {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 移位量
    pub shamt: u8,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.slli", mnemonic: "slli", funct3: 1, arith: false, word: false, rvc: &[Rvc::Slli] };

impl From<Fields> for Slli {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, shamt: f.shamt, c: f.c }
    }
}

impl Slli {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, shamt: self.shamt, c: self.c }
    }
}

impl<'a> Op<'a> for Slli {
    const NAME: &str = "slli";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Slli {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Slli {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Slli {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Slli {
    const MNEMONICS: &'static [&'static str] = &["slli", "c.slli"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Slli {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Slli {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Slli.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Slli {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Slli>(&[
            ("slli a0, a1, 63", 0x03F5_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Slli>(&["slli a0, a1, 64", "slli a0, a1, -1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Slli>(&[
            ("slli a0, a0, 3", &[0x0E, 0x05], "slli a0, a0, 3"),
            ("slli a0, a0, 63", &[0x7E, 0x15], "slli a0, a0, 63"),
            ("slli a0, a1, 3", &[0x13, 0x95, 0x35, 0x00], "slli a0, a1, 3"),
            ("c.slli t0, 1", &[0x86, 0x02], "slli t0, t0, 1"),
        ]);
    }
}
