//! `x86.cmp_mr`：CMP（内存、寄存器），`cmp [m], r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CMP：比较（减，只写标志）（内存、寄存器）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CmpMr {
    /// 内存操作数
    pub mem: Mem,
    /// 源寄存器的值
    pub src: ValueId,
    /// 操作宽度
    pub size: Size,
}

const FORM: Form = Form { op: "x86.cmp_mr", mnemonic: "cmp", digit: 7, shape: Shape::MR, carry: false, compare: true, test: false };

impl From<Fields> for CmpMr {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, src: f.src, size: f.size }
    }
}

impl CmpMr {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), src: self.src, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for CmpMr {
    const NAME: &str = "cmp_mr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for CmpMr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CmpMr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CmpMr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CmpMr {
    const MNEMONICS: &'static [&'static str] = &["cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CmpMr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CmpMr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CmpMr {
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
        check_asm_mc::<CmpMr>(&[
            ("cmp qword ptr [rcx + 8], rax", &[0x48, 0x39, 0x41, 0x08]),
            ("cmp byte ptr [rsp], al", &[0x38, 0x04, 0x24]),
            ("cmp dword ptr [r12 + 4*r13 + 4096], r15d", &[0x47, 0x39, 0xBC, 0xAC, 0x00, 0x10, 0x00, 0x00]),
            ("cmp word ptr [16], dx", &[0x66, 0x39, 0x14, 0x25, 0x10, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CmpMr>(&["cmp dword ptr [rcx], rax"]);
    }
}
