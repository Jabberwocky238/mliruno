//! `x86.test_ri`：TEST（寄存器、立即数），`test r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// TEST：按位与（只写标志）（寄存器、立即数）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TestRi {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 操作宽度
    pub size: Size,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.test_ri", mnemonic: "test", digit: 0, shape: Shape::RI, carry: false, compare: true, test: true };

impl From<Fields> for TestRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, size: f.size, enc: f.enc }
    }
}

impl TestRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for TestRi {
    const NAME: &str = "test_ri";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for TestRi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for TestRi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for TestRi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for TestRi {
    const MNEMONICS: &'static [&'static str] = &["test"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for TestRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for TestRi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for TestRi {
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
        check_asm_mc::<TestRi>(&[
            ("test rax, 1", &[0x48, 0xA9, 0x01, 0x00, 0x00, 0x00]),
            ("test ecx, 1000", &[0xF7, 0xC1, 0xE8, 0x03, 0x00, 0x00]),
            ("test al, 1", &[0xA8, 0x01]),
            ("test cl, -1", &[0xF6, 0xC1, 0xFF]),
            ("test r9w, 1000", &[0x66, 0x41, 0xF7, 0xC1, 0xE8, 0x03]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<TestRi>(&["test rax, 2147483648", "test al, 256", "test rax, rcx"]);
    }
}
