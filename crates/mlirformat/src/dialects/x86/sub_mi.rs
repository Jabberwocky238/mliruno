//! `x86.sub_mi`：SUB（内存、立即数），`sub [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SUB：减（内存、立即数）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubMi {
    /// 内存操作数
    pub mem: Mem,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 操作宽度
    pub size: Size,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.sub_mi", mnemonic: "sub", digit: 5, shape: Shape::MI, carry: false, compare: false, test: false };

impl From<Fields> for SubMi {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, imm: f.imm, size: f.size, enc: f.enc }
    }
}

impl SubMi {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for SubMi {
    const NAME: &str = "sub_mi";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for SubMi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SubMi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SubMi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SubMi {
    const MNEMONICS: &'static [&'static str] = &["sub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubMi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubMi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubMi {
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
        check_asm_mc::<SubMi>(&[
            ("sub qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x6C, 0x91, 0x08, 0x01]),
            ("sub dword ptr [rax], 1000", &[0x81, 0x28, 0xE8, 0x03, 0x00, 0x00]),
            ("sub byte ptr [rax], -1", &[0x80, 0x28, 0xFF]),
            ("sub word ptr [rbx], 1000", &[0x66, 0x81, 0x2B, 0xE8, 0x03]),
            ("sub qword ptr [rip + 16], -128", &[0x48, 0x83, 0x2D, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubMi>(&["sub [rax], 1", "sub qword ptr [rax], 2147483648"]);
    }
}
