//! `x86.cmp_rr`：CMP（寄存器、寄存器），`cmp r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CMP：比较（减，只写标志）（寄存器、寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CmpRr {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 源寄存器的值
    pub src: ValueId,
    /// 操作宽度
    pub size: Size,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.cmp_rr", mnemonic: "cmp", digit: 7, shape: Shape::RR, carry: false, compare: true, test: false };

impl From<Fields> for CmpRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, size: f.size, enc: f.enc }
    }
}

impl CmpRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for CmpRr {
    const NAME: &str = "cmp_rr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for CmpRr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CmpRr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CmpRr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CmpRr {
    const MNEMONICS: &'static [&'static str] = &["cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CmpRr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CmpRr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CmpRr {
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
        check_asm_mc::<CmpRr>(&[
            ("cmp rax, rcx", &[0x48, 0x39, 0xC8]),
            ("cmp eax, ecx", &[0x39, 0xC8]),
            ("cmp ax, cx", &[0x66, 0x39, 0xC8]),
            ("cmp al, cl", &[0x38, 0xC8]),
            ("cmp r8, r9", &[0x4D, 0x39, 0xC8]),
            ("cmp r8b, sil", &[0x41, 0x38, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CmpRr>(&["cmp rax, ecx", "cmp rax, 1"]);
    }
}
