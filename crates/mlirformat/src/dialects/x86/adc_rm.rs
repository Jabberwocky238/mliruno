//! `x86.adc_rm`：ADC（寄存器、内存），`adc r, [m]`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADC：带进位加（寄存器、内存）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdcRm {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 内存操作数
    pub mem: Mem,
    /// 读入的条件标志（进位）
    pub flags: ValueId,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
}

const FORM: Form = Form { op: "x86.adc_rm", mnemonic: "adc", digit: 2, shape: Shape::RM, carry: true, compare: false, test: false };

impl From<Fields> for AdcRm {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, mem: f.mem, flags: f.flags, rd: f.rd }
    }
}

impl AdcRm {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, mem: self.mem.clone(), flags: self.flags, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for AdcRm {
    const NAME: &str = "adc_rm";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AdcRm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AdcRm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AdcRm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AdcRm {
    const MNEMONICS: &'static [&'static str] = &["adc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AdcRm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AdcRm {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AdcRm {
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
        check_asm_mc::<AdcRm>(&[
            ("adc rax, qword ptr [rcx]", &[0x48, 0x13, 0x01]),
            ("adc al, byte ptr [rsp + 4*rbx - 8]", &[0x12, 0x44, 0x9C, 0xF8]),
            ("adc cx, word ptr [r13]", &[0x66, 0x41, 0x13, 0x4D, 0x00]),
            ("adc r8d, dword ptr [rbp + 128]", &[0x44, 0x13, 0x85, 0x80, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AdcRm>(&["adc rax, dword ptr [rcx]", "adc rax, [ecx]"]);
    }
}
