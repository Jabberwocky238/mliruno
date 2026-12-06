//! `x86.sub_ri`：SUB（寄存器、立即数），`sub r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SUB：减（寄存器、立即数）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubRi {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.sub_ri", mnemonic: "sub", digit: 5, shape: Shape::RI, carry: false, compare: false, test: false };

impl From<Fields> for SubRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, rd: f.rd, enc: f.enc }
    }
}

impl SubRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SubRi {
    const NAME: &str = "sub_ri";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SubRi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SubRi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SubRi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SubRi {
    const MNEMONICS: &'static [&'static str] = &["sub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubRi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubRi {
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
        check_asm_mc::<SubRi>(&[
            ("sub rax, 1", &[0x48, 0x83, 0xE8, 0x01]),
            ("sub rax, 1000", &[0x48, 0x2D, 0xE8, 0x03, 0x00, 0x00]),
            ("sub ecx, 1000", &[0x81, 0xE9, 0xE8, 0x03, 0x00, 0x00]),
            ("sub al, 5", &[0x2C, 0x05]),
            ("sub ax, 1000", &[0x66, 0x2D, 0xE8, 0x03]),
            ("sub r9d, -1", &[0x41, 0x83, 0xE9, 0xFF]),
            ("sub cl, -1", &[0x80, 0xE9, 0xFF]),
            ("sub r12, -2147483648", &[0x49, 0x81, 0xEC, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubRi>(&["sub rax, 2147483648", "sub al, 256", "sub rax, rcx"]);
    }
}
