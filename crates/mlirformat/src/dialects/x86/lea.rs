//! `x86.lea`：LEA：取有效地址，`lea r, [m]`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::mov::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LEA：取有效地址
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lea {
    /// 内存操作数
    pub mem: Mem,
    /// 结果寄存器（位宽即操作宽度）
    pub rd: Gpr,
}

const FORM: Form = Form { op: "x86.lea", shape: Shape::Lea };

impl From<Fields> for Lea {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, rd: f.rd }
    }
}

impl Lea {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Lea {
    const NAME: &str = "lea";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Lea {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Lea {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Lea {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Lea {
    const MNEMONICS: &'static [&'static str] = &["lea"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Lea {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Lea {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Lea {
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
        check_asm_mc::<Lea>(&[
            ("lea rax, [rcx + 2*rdx - 4]", &[0x48, 0x8D, 0x44, 0x51, 0xFC]),
            ("lea eax, [rcx + rdx]", &[0x8D, 0x04, 0x11]),
            ("lea rax, [4*rcx]", &[0x48, 0x8D, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00]),
            ("lea rax, [rsp]", &[0x48, 0x8D, 0x04, 0x24]),
            ("lea rax, [rbp]", &[0x48, 0x8D, 0x45, 0x00]),
            ("lea r13, [r13 + 8*r12 + 2147483647]", &[0x4F, 0x8D, 0xAC, 0xE5, 0xFF, 0xFF, 0xFF, 0x7F]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Lea>(&["lea al, [rax]", "lea ax, [rax]", "lea rax, [rsp*2]"]);
    }
}
