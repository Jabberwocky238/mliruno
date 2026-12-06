//! `riscv.sw`：SW，`sw rs2, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::symbol::Lo12;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SW：存字
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sw {
    /// 存的数据 rs2
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// 压缩编码：`None` 随方言（开了 C 且编得出就压），`Some(false)` 不压，`Some(true)` 必须压（汇编写成 `c.` 形式）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.sw", mnemonic: "sw", funct3: 2, store: true, fp: false, rvc: &[Rvc::Sw, Rvc::Swsp] };

impl From<Fields> for Sw {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset, c: f.c }
    }
}

impl Sw {
    fn fields(&self) -> Fields {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Sw {
    const NAME: &str = "sw";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Sw {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Sw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Sw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Sw {
    const MNEMONICS: &'static [&'static str] = &["sw", "c.sw", "c.swsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Sw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Sw.pattern(), Rvc::Swsp.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sw {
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
        check_asm_mc::<Sw>(&[
            ("sw a0, 2047(a1)", 0x7EA5_AFA3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sw>(&["sw a0, -2049(a1)"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Sw>(&[
            ("sw a0, 0(a1)", &[0x88, 0xC1], "sw a0, 0(a1)"),
            ("sw a0, 124(a1)", &[0xE8, 0xDD], "sw a0, 124(a1)"),
            ("sw a0, 4(sp)", &[0x2A, 0xC2], "sw a0, 4(sp)"),
            ("sw zero, 4(sp)", &[0x02, 0xC2], "sw zero, 4(sp)"),
            ("sw a0, 2(a1)", &[0x23, 0xA1, 0xA5, 0x00], "sw a0, 2(a1)"),
            ("c.sw a0, 4(a1)", &[0xC8, 0xC1], "sw a0, 4(a1)"),
            ("c.swsp ra, 8(sp)", &[0x06, 0xC4], "sw ra, 8(sp)"),
        ]);
    }
}
