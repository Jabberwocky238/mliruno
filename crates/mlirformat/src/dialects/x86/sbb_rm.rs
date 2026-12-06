//! `x86.sbb_rm`：SBB（寄存器、内存），`sbb r, [m]`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SBB：带借位减（寄存器、内存）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SbbRm {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 内存操作数
    pub mem: Mem,
    /// 读入的条件标志（进位）
    pub flags: ValueId,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
}

const FORM: Form = Form { op: "x86.sbb_rm", mnemonic: "sbb", digit: 3, shape: Shape::RM, carry: true, compare: false, test: false };

impl From<Fields> for SbbRm {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, mem: f.mem, flags: f.flags, rd: f.rd }
    }
}

impl SbbRm {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, mem: self.mem.clone(), flags: self.flags, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SbbRm {
    const NAME: &str = "sbb_rm";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SbbRm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SbbRm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SbbRm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SbbRm {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SbbRm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SbbRm {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SbbRm {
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
        check_asm_mc::<SbbRm>(&[
            ("sbb rax, qword ptr [rcx]", &[0x48, 0x1B, 0x01]),
            ("sbb al, byte ptr [rsp + 4*rbx - 8]", &[0x1A, 0x44, 0x9C, 0xF8]),
            ("sbb cx, word ptr [r13]", &[0x66, 0x41, 0x1B, 0x4D, 0x00]),
            ("sbb r8d, dword ptr [rbp + 128]", &[0x44, 0x1B, 0x85, 0x80, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbRm>(&["sbb rax, dword ptr [rcx]", "sbb rax, [ecx]"]);
    }
}
