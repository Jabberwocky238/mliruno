//! `x86.mov_mi`：MOV（内存、立即数），`mov [m], imm`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::mov::{Fields, Form, Shape};
use super::mem::Mem;
use super::reg::Size;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MOV：传送（内存、立即数）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovMi {
    /// 内存操作数
    pub mem: Mem,
    /// 立即数（按位宽符号扩展）
    pub imm: i64,
    /// 操作宽度
    pub size: Size,
}

const FORM: Form = Form { op: "x86.mov_mi", shape: Shape::MI };

impl From<Fields> for MovMi {
    fn from(f: Fields) -> Self {
        Self { mem: f.mem, imm: f.imm, size: f.size }
    }
}

impl MovMi {
    fn fields(&self) -> Fields {
        Fields { mem: self.mem.clone(), imm: self.imm, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for MovMi {
    const NAME: &str = "mov_mi";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for MovMi {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for MovMi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for MovMi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovMi {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for MovMi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for MovMi {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for MovMi {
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
        check_asm_mc::<MovMi>(&[
            ("mov dword ptr [rax], 5", &[0xC7, 0x00, 0x05, 0x00, 0x00, 0x00]),
            ("mov qword ptr [rax], -5", &[0x48, 0xC7, 0x00, 0xFB, 0xFF, 0xFF, 0xFF]),
            ("mov byte ptr [rax], 1", &[0xC6, 0x00, 0x01]),
            ("mov word ptr [rax], 1000", &[0x66, 0xC7, 0x00, 0xE8, 0x03]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovMi>(&["mov [rax], 1", "mov qword ptr [rax], 4294967295"]);
    }
}
