//! `x86.sbb_ri`：SBB（寄存器、立即数），`sbb r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SBB：带借位减（寄存器、立即数）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SbbRi {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 读入的条件标志（进位）
    pub flags: ValueId,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.sbb_ri", mnemonic: "sbb", digit: 3, shape: Shape::RI, carry: true, compare: false, test: false };

impl From<Fields> for SbbRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, flags: f.flags, rd: f.rd, enc: f.enc }
    }
}

impl SbbRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, flags: self.flags, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SbbRi {
    const NAME: &str = "sbb_ri";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SbbRi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SbbRi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SbbRi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SbbRi {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SbbRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SbbRi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SbbRi {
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
        check_asm_mc::<SbbRi>(&[
            ("sbb rax, 1", &[0x48, 0x83, 0xD8, 0x01]),
            ("sbb rax, 1000", &[0x48, 0x1D, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb ecx, 1000", &[0x81, 0xD9, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb al, 5", &[0x1C, 0x05]),
            ("sbb ax, 1000", &[0x66, 0x1D, 0xE8, 0x03]),
            ("sbb r9d, -1", &[0x41, 0x83, 0xD9, 0xFF]),
            ("sbb cl, -1", &[0x80, 0xD9, 0xFF]),
            ("sbb r12, -2147483648", &[0x49, 0x81, 0xDC, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbRi>(&["sbb rax, 2147483648", "sbb al, 256", "sbb rax, rcx"]);
    }
}
