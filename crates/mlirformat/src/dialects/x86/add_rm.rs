//! `x86.add_rm`：ADD（寄存器、内存），`add r, [m]`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADD：加（寄存器、内存）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddRm {
    /// 第一个（目的）操作数寄存器的值
    pub dst: ValueId,
    /// 内存操作数
    pub mem: Mem,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
}

const FORM: Form = Form { op: "x86.add_rm", mnemonic: "add", digit: 0, shape: Shape::RM, carry: false, compare: false, test: false };

impl From<Fields> for AddRm {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, mem: f.mem, rd: f.rd }
    }
}

impl AddRm {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, mem: self.mem.clone(), rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for AddRm {
    const NAME: &str = "add_rm";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AddRm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AddRm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AddRm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AddRm {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AddRm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AddRm {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AddRm {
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
        check_asm_mc::<AddRm>(&[
            ("add rax, qword ptr [rcx]", &[0x48, 0x03, 0x01]),
            ("add al, byte ptr [rsp + 4*rbx - 8]", &[0x02, 0x44, 0x9C, 0xF8]),
            ("add cx, word ptr [r13]", &[0x66, 0x41, 0x03, 0x4D, 0x00]),
            ("add r8d, dword ptr [rbp + 128]", &[0x44, 0x03, 0x85, 0x80, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AddRm>(&["add rax, dword ptr [rcx]", "add rax, [ecx]"]);
    }
}
