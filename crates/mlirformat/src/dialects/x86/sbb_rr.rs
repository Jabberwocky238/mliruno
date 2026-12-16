//! `x86.sbb_rr`：SBB（寄存器、寄存器），`sbb r, r`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::reg::{Eflags, Gpr};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// SBB：带借位减（寄存器、寄存器）
#[mlir::op(
    "x86.sbb_rr",
    generic_only,
    mcfmt = "8: 18 /r | 16: 66 19 /r | 32: 19 /r | 64: REX.W 19 /r | 8: 1A /r (RM) | 16: 66 1B /r (RM) | 32: 1B /r (RM) | 64: REX.W 1B /r (RM)",
    op_en = "MR",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SbbRr {
    /// 第一个（目的）操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 源寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
    /// 读入的条件标志（进位）
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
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

const FORM: Form = Form { op: "x86.sbb_rr", mnemonic: "sbb", shape: Shape::RR, carry: true, compare: false };

impl From<Fields> for SbbRr {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, src: f.src, flags: f.flags, enc: f.enc, rd: f.rd, eflags: Eflags, ..Self::default() }
    }
}

impl SbbRr {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, src: self.src, flags: self.flags, enc: self.enc, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for SbbRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for SbbRr {
    const MNEMONICS: &'static [&'static str] = &["sbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for SbbRr {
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
        check_asm_mc::<SbbRr>(&[
            ("sbb rax, rcx", &[0x48, 0x19, 0xC8]),
            ("sbb eax, ecx", &[0x19, 0xC8]),
            ("sbb ax, cx", &[0x66, 0x19, 0xC8]),
            ("sbb al, cl", &[0x18, 0xC8]),
            ("sbb r8, r9", &[0x4D, 0x19, 0xC8]),
            ("sbb r8b, sil", &[0x41, 0x18, 0xF0]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbRr>(&["sbb rax, ecx", "sbb rax, 1"]);
    }
}
