//! `x86.sbb_mr`：SBB（内存、寄存器），`sbb [m], r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SBB：带借位减（内存、寄存器）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SbbMr {
    /// 内存操作数
    pub mem: Mem,
    /// 源寄存器的值
    pub src: ValueId,
    /// 读入的条件标志（进位）
    pub flags: ValueId,
    /// 操作宽度
    pub size: Size,
}

const FORM: Form = Form { op: "x86.sbb_mr", mnemonic: "sbb", digit: 3, shape: Shape::MR, carry: true, compare: false, test: false };

impl From<Fields> for SbbMr {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, src: f.src, flags: f.flags, size: f.size }
    }
}

impl SbbMr {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), src: self.src, flags: self.flags, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SbbMr {
    const NAME: &str = "sbb_mr";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SbbMr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SbbMr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SbbMr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SbbMr {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SbbMr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SbbMr {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SbbMr {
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
        check_asm_mc::<SbbMr>(&[
            ("sbb qword ptr [rcx + 8], rax", &[0x48, 0x19, 0x41, 0x08]),
            ("sbb byte ptr [rsp], al", &[0x18, 0x04, 0x24]),
            ("sbb dword ptr [r12 + 4*r13 + 4096], r15d", &[0x47, 0x19, 0xBC, 0xAC, 0x00, 0x10, 0x00, 0x00]),
            ("sbb word ptr [16], dx", &[0x66, 0x19, 0x14, 0x25, 0x10, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbMr>(&["sbb dword ptr [rcx], rax"]);
    }
}
