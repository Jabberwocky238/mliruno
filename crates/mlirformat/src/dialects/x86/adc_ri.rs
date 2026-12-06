//! `x86.adc_ri`：ADC（寄存器、立即数），`adc r, imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADC：带进位加（寄存器、立即数）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AdcRi {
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

const FORM: Form = Form { op: "x86.adc_ri", mnemonic: "adc", digit: 2, shape: Shape::RI, carry: true, compare: false, test: false };

impl From<Fields> for AdcRi {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, imm: f.imm, flags: f.flags, rd: f.rd, enc: f.enc }
    }
}

impl AdcRi {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, imm: self.imm, flags: self.flags, rd: self.rd, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for AdcRi {
    const NAME: &str = "adc_ri";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AdcRi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AdcRi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AdcRi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AdcRi {
    const MNEMONICS: &'static [&'static str] = &["adc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AdcRi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AdcRi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AdcRi {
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
        check_asm_mc::<AdcRi>(&[
            ("adc rax, 1", &[0x48, 0x83, 0xD0, 0x01]),
            ("adc rax, 1000", &[0x48, 0x15, 0xE8, 0x03, 0x00, 0x00]),
            ("adc ecx, 1000", &[0x81, 0xD1, 0xE8, 0x03, 0x00, 0x00]),
            ("adc al, 5", &[0x14, 0x05]),
            ("adc ax, 1000", &[0x66, 0x15, 0xE8, 0x03]),
            ("adc r9d, -1", &[0x41, 0x83, 0xD1, 0xFF]),
            ("adc cl, -1", &[0x80, 0xD1, 0xFF]),
            ("adc r12, -2147483648", &[0x49, 0x81, 0xD4, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AdcRi>(&["adc rax, 2147483648", "adc al, 256", "adc rax, rcx"]);
    }
}
