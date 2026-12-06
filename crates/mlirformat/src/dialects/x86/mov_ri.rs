//! `x86.mov_ri`：MOV（寄存器、立即数），`mov r, imm`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::mov::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MOV：传送（寄存器、立即数）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MovRi {
    /// 8 / 16 位写时目的寄存器的旧值
    pub old: Option<ValueId>,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.mov_ri", shape: Shape::RI };

impl From<Fields> for MovRi {
    fn from(f: Fields) -> Self {
        Self { old: f.old, imm: f.imm, rd: f.rd, enc: f.enc }
    }
}

impl MovRi {
    fn fields(&self) -> Fields {
        Fields { old: self.old, imm: self.imm, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for MovRi {
    const NAME: &str = "mov_ri";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for MovRi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for MovRi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for MovRi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovRi {
    const MNEMONICS: &'static [&'static str] = &["mov", "movabs"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for MovRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for MovRi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for MovRi {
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
        check_asm_mc::<MovRi>(&[
            ("mov eax, 1", &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            ("mov rax, 1", &[0x48, 0xC7, 0xC0, 0x01, 0x00, 0x00, 0x00]),
            ("mov rax, -1", &[0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]),
            ("movabs rax, 4886718345", &[0x48, 0xB8, 0x89, 0x67, 0x45, 0x23, 0x01, 0x00, 0x00, 0x00]),
            ("mov al, -1", &[0xB0, 0xFF]),
            ("mov r10w, 1000", &[0x66, 0x41, 0xBA, 0xE8, 0x03]),
            ("mov r11d, 4294967295", &[0x41, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF]),
            ("mov r9, -2147483648", &[0x49, 0xC7, 0xC1, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovRi>(&["mov eax, 4294967296", "movabs eax, 1", "mov al, 256"]);
    }
}
