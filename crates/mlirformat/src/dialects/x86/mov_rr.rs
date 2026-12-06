//! `x86.mov_rr`：MOV（寄存器、寄存器），`mov r, r`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::mov::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MOV：传送（寄存器、寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MovRr {
    /// 源寄存器的值
    pub src: ValueId,
    /// 8 / 16 位写时目的寄存器的旧值
    pub old: Option<ValueId>,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.mov_rr", shape: Shape::RR };

impl From<Fields> for MovRr {
    fn from(f: Fields) -> Self {
        Self { src: f.src, old: f.old, rd: f.rd, enc: f.enc }
    }
}

impl MovRr {
    fn fields(&self) -> Fields {
        Fields { src: self.src, old: self.old, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for MovRr {
    const NAME: &str = "mov_rr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for MovRr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for MovRr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for MovRr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovRr {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for MovRr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for MovRr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for MovRr {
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
        check_asm_mc::<MovRr>(&[
            ("mov rax, rcx", &[0x48, 0x89, 0xC8]),
            ("mov r8b, sil", &[0x41, 0x88, 0xF0]),
            ("mov ax, r9w", &[0x66, 0x44, 0x89, 0xC8]),
            ("mov eax, r15d", &[0x44, 0x89, 0xF8]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovRr>(&["mov rax, ecx"]);
    }
}
