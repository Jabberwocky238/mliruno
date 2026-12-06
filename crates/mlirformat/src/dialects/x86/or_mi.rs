//! `x86.or_mi`：OR（内存、立即数），`or [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::alu::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// OR：按位或（内存、立即数）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrMi {
    /// 内存操作数
    pub mem: Mem,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 操作宽度
    pub size: Size,
    /// 编码变体（0 为最短；见族文档）
    pub enc: u8,
}

const FORM: Form = Form { op: "x86.or_mi", mnemonic: "or", digit: 1, shape: Shape::MI, carry: false, compare: false, test: false };

impl From<Fields> for OrMi {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, imm: f.imm, size: f.size, enc: f.enc }
    }
}

impl OrMi {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> Op<'a> for OrMi {
    const NAME: &str = "or_mi";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for OrMi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for OrMi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for OrMi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for OrMi {
    const MNEMONICS: &'static [&'static str] = &["or"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for OrMi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for OrMi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for OrMi {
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
        check_asm_mc::<OrMi>(&[
            ("or qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x4C, 0x91, 0x08, 0x01]),
            ("or dword ptr [rax], 1000", &[0x81, 0x08, 0xE8, 0x03, 0x00, 0x00]),
            ("or byte ptr [rax], -1", &[0x80, 0x08, 0xFF]),
            ("or word ptr [rbx], 1000", &[0x66, 0x81, 0x0B, 0xE8, 0x03]),
            ("or qword ptr [rip + 16], -128", &[0x48, 0x83, 0x0D, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<OrMi>(&["or [rax], 1", "or qword ptr [rax], 2147483648"]);
    }
}
