//! `x86.and_rr`：AND（寄存器、寄存器），`and r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// AND：按位与（寄存器、寄存器）
#[mlir::op(
    "x86.and_rr",
    generic_only,
    mcfmt = "8: 20 /r | 16: 66 21 /r | 32: 21 /r | 64: REX.W 21 /r | 8: 22 /r (RM) | 16: 66 23 /r (RM) | 32: 23 /r (RM) | 64: REX.W 23 /r (RM)",
    op_en = "MR",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct AndRr {
    /// 第一个（目的）操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 源寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器（同第一个操作数）
    #[dtype]
    pub rd: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const FORM: Form = Form { op: "x86.and_rr", mnemonic: "and", shape: Shape::RR, carry: false, compare: false };

impl From<Fields> for AndRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl AndRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for AndRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for AndRr {
    const MNEMONICS: &'static [&'static str] = &["and"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for AndRr {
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
        check_asm_mc::<AndRr>(&[
            ("and rax, rcx", &[0x48, 0x21, 0xC8]),
            ("and eax, ecx", &[0x21, 0xC8]),
            ("and ax, cx", &[0x66, 0x21, 0xC8]),
            ("and al, cl", &[0x20, 0xC8]),
            ("and r8, r9", &[0x4D, 0x21, 0xC8]),
            ("and r8b, sil", &[0x41, 0x20, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndRr>(&["and rax, ecx", "and rax, 1"]);
    }
}
