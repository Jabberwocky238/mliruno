//! `x86.or_rr`：OR（寄存器、寄存器），`or r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// OR：按位或（寄存器、寄存器）
#[mlir::op(
    "x86.or_rr",
    generic_only,
    mcfmt = "8: 08 /r | 16: 66 09 /r | 32: 09 /r | 64: REX.W 09 /r | 8: 0A /r (RM) | 16: 66 0B /r (RM) | 32: 0B /r (RM) | 64: REX.W 0B /r (RM)",
    op_en = "MR",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct OrRr {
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

const FORM: Form = Form { op: "x86.or_rr", mnemonic: "or", shape: Shape::RR, carry: false, compare: false };

impl From<Fields> for OrRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl OrRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for OrRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for OrRr {
    const MNEMONICS: &'static [&'static str] = &["or"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for OrRr {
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
        check_asm_mc::<OrRr>(&[
            ("or rax, rcx", &[0x48, 0x09, 0xC8]),
            ("or eax, ecx", &[0x09, 0xC8]),
            ("or ax, cx", &[0x66, 0x09, 0xC8]),
            ("or al, cl", &[0x08, 0xC8]),
            ("or r8, r9", &[0x4D, 0x09, 0xC8]),
            ("or r8b, sil", &[0x41, 0x08, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<OrRr>(&["or rax, ecx", "or rax, 1"]);
    }
}
