//! `x86.and_rr`：AND（寄存器、寄存器），`and r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// AND：按位与（寄存器、寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AndRr {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 源寄存器的值
    pub src: ValueId,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.and_rr", mnemonic: "and", digit: 4, shape: Shape::RR, carry: false, compare: false, test: false };

impl From<Fields> for AndRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, rd: f.rd, enc: f.enc }
    }
}

impl AndRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for AndRr {
    const NAME: &str = "and_rr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AndRr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AndRr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AndRr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AndRr {
    const MNEMONICS: &'static [&'static str] = &["and"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AndRr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AndRr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AndRr {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AndRr>(&[
            ("and rax, rcx", &[0x48, 0x21, 0xC8]),
            ("and eax, ecx", &[0x21, 0xC8]),
            ("and ax, cx", &[0x66, 0x21, 0xC8]),
            ("and al, cl", &[0x20, 0xC8]),
            ("and r8, r9", &[0x4D, 0x21, 0xC8]),
            ("and r8b, sil", &[0x41, 0x20, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndRr>(&["and rax, ecx", "and rax, 1"]);
    }
}
