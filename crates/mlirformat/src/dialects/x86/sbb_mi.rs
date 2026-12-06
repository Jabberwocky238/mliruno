//! `x86.sbb_mi`：SBB（内存、立即数），`sbb [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SBB：带借位减（内存、立即数）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SbbMi {
    /// 内存操作数
    pub mem: Mem,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 读入的条件标志（进位）
    pub flags: ValueId,
    /// 操作宽度
    pub size: Size,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.sbb_mi", mnemonic: "sbb", digit: 3, shape: Shape::MI, carry: true, compare: false, test: false };

impl From<Fields> for SbbMi {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, imm: f.imm, flags: f.flags, size: f.size, enc: f.enc }
    }
}

impl SbbMi {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), imm: self.imm, flags: self.flags, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SbbMi {
    const NAME: &str = "sbb_mi";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SbbMi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SbbMi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SbbMi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SbbMi {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SbbMi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SbbMi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SbbMi {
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
        check_asm_mc::<SbbMi>(&[
            ("sbb qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x5C, 0x91, 0x08, 0x01]),
            ("sbb dword ptr [rax], 1000", &[0x81, 0x18, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb byte ptr [rax], -1", &[0x80, 0x18, 0xFF]),
            ("sbb word ptr [rbx], 1000", &[0x66, 0x81, 0x1B, 0xE8, 0x03]),
            ("sbb qword ptr [rip + 16], -128", &[0x48, 0x83, 0x1D, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbMi>(&["sbb [rax], 1", "sbb qword ptr [rax], 2147483648"]);
    }
}
