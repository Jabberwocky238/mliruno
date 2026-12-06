//! `riscv.srli`：SRLI，`srli rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::shift::{Fields, Form};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SRLI：逻辑右移立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Srli {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 移位量
    pub shamt: u8,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.srli", mnemonic: "srli", funct3: 5, arith: false, word: false, rvc: &[Rvc::Srli] };

impl From<Fields> for Srli {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, shamt: f.shamt, c: f.c }
    }
}

impl Srli {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, shamt: self.shamt, c: self.c }
    }
}

impl<'a> Op<'a> for Srli {
    const NAME: &str = "srli";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Srli {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Srli {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Srli {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Srli {
    const MNEMONICS: &'static [&'static str] = &["srli", "c.srli"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Srli {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Srli {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Srli.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Srli {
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
        check_asm_mc::<Srli>(&[
            ("srli a0, a1, 1", 0x0015_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Srli>(&["srli a0, a1, 64", "srli a0, a1, -1"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Srli>(&[
            ("srli a0, a0, 3", &[0x0D, 0x81], "srli a0, a0, 3"),
            ("srli a5, a5, 40", &[0xA1, 0x93], "srli a5, a5, 40"),
            ("srli t0, t0, 1", &[0x93, 0xD2, 0x12, 0x00], "srli t0, t0, 1"),
            ("c.srli a1, 2", &[0x89, 0x81], "srli a1, a1, 2"),
        ]);
    }
}
