//! `x86.mov_mr`：MOV（内存、寄存器），`mov [m], r`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::mov::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MOV：传送（内存、寄存器）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovMr {
    /// 内存操作数
    pub mem: Mem,
    /// 源寄存器的值
    pub src: ValueId,
    /// 操作宽度
    pub size: Size,
}

const FORM: Form = Form { op: "x86.mov_mr", shape: Shape::MR };

impl From<Fields> for MovMr {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, src: f.src, size: f.size }
    }
}

impl MovMr {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), src: self.src, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for MovMr {
    const NAME: &str = "mov_mr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for MovMr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for MovMr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for MovMr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovMr {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for MovMr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for MovMr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for MovMr {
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
        check_asm_mc::<MovMr>(&[
            ("mov qword ptr [rsp + 8], rax", &[0x48, 0x89, 0x44, 0x24, 0x08]),
            ("mov byte ptr [rbp - 1], sil", &[0x40, 0x88, 0x75, 0xFF]),
            ("mov word ptr [rax], r8w", &[0x66, 0x44, 0x89, 0x00]),
            ("mov dword ptr [4*rcx], eax", &[0x89, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovMr>(&["mov dword ptr [rcx], rax"]);
    }
}
