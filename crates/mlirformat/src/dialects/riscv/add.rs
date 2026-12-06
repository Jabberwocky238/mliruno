//! `riscv.add`：ADD，`add rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::rtype::{Fields, Form};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADD：加
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Add {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 源寄存器 rs2
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.add", mnemonic: "add", aliases: &[], funct7: 0x0, funct3: 0, word: false, rvc: &[Rvc::Add, Rvc::Mv] };

impl From<Fields> for Add {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, rd: f.rd, c: f.c }
    }
}

impl Add {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, rd: self.rd, c: self.c }
    }
}

impl<'a> Op<'a> for Add {
    const NAME: &str = "add";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Add {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Add {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Add {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Add {
    const MNEMONICS: &'static [&'static str] = &["add", "c.add", "c.mv"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Add {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Add {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Add.pattern(), Rvc::Mv.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Add {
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
        check_asm_mc::<Add>(&[
            ("add a0, a1, a2", 0x00C5_8533),
            ("add zero, t6, s11", 0x01BF_8033),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Add>(&["add a0, a1", "add a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Add>(&[
            ("add a0, a0, a1", &[0x2E, 0x95], "add a0, a0, a1"),
            ("add a0, a1, a0", &[0x2E, 0x95], "add a0, a0, a1"),
            ("add a0, zero, a1", &[0x2E, 0x85], "add a0, zero, a1"),
            ("add a0, a1, zero", &[0x2E, 0x85], "add a0, zero, a1"),
            ("add a0, a1, a2", &[0x33, 0x85, 0xC5, 0x00], "add a0, a1, a2"),
            ("c.add a0, a1", &[0x2E, 0x95], "add a0, a0, a1"),
            ("c.mv a0, a1", &[0x2E, 0x85], "add a0, zero, a1"),
            ("add zero, a0, a1", &[0x33, 0x00, 0xB5, 0x00], "add zero, a0, a1"),
        ]);
    }
}
