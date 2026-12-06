//! `x86.test_rr`：TEST（寄存器、寄存器），`test r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// TEST：按位与（只写标志）（寄存器、寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TestRr {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 源寄存器的值
    pub src: ValueId,
    /// 操作宽度
    pub size: Size,
}

const FORM: Form = Form { op: "x86.test_rr", mnemonic: "test", digit: 0, shape: Shape::RR, carry: false, compare: true, test: true };

impl From<Fields> for TestRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, size: f.size }
    }
}

impl TestRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for TestRr {
    const NAME: &str = "test_rr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for TestRr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for TestRr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for TestRr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for TestRr {
    const MNEMONICS: &'static [&'static str] = &["test"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for TestRr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for TestRr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for TestRr {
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
        check_asm_mc::<TestRr>(&[
            ("test rax, rcx", &[0x48, 0x85, 0xC8]),
            ("test eax, ecx", &[0x85, 0xC8]),
            ("test ax, cx", &[0x66, 0x85, 0xC8]),
            ("test al, cl", &[0x84, 0xC8]),
            ("test r8, r9", &[0x4D, 0x85, 0xC8]),
            ("test r8b, sil", &[0x41, 0x84, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<TestRr>(&["test rax, ecx", "test rax, 1"]);
    }
}
