//! `x86.lea`：LEA：取有效地址，`lea r, [m]`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::mov::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::Gpr;
use super::sdm::{Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// LEA：取有效地址
#[mlir::op(
    "x86.lea",
    generic_only,
    mcfmt = "32: 8D /r | 64: REX.W 8D /r",
    op_en = "RM",
    traits(NoMemoryEffect, AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Lea {
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 结果寄存器（位宽即操作宽度）
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "x86.lea", shape: Shape::Lea };

impl From<Fields> for Lea {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), rd: f.rd, ..Self::default() }
    }
}

impl Lea {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Lea {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Lea {
    const MNEMONICS: &'static [&'static str] = &["lea"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for Lea {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, &p.sdm_rows())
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
