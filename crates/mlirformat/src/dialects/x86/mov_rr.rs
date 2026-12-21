//! `x86.mov_rr`：MOV（寄存器、寄存器），`mov r, r`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::mem::Mem;
use super::mov::{Form, MovInsn, Shape};
use super::reg::{Gpr, Size};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// MOV：传送（寄存器、寄存器）
#[mlir::op(
    "x86.mov_rr",
    generic_only,
    mcfmt = "8: 88 /r | 16: 66 89 /r | 32: 89 /r | 64: REX.W 89 /r | 8: 8A /r (RM) | 16: 66 8B /r (RM) | 32: 8B /r (RM) | 64: REX.W 8B /r (RM)",
    op_en = "MR",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MovRr {
    /// 源寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
    /// 8 / 16 位写时目的寄存器的旧值
    pub old: Option<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器（位宽即操作宽度）
    #[dtype]
    pub rd: Gpr,
}

impl MovInsn for MovRr {
    const FORM: Form = Form { op: "x86.mov_rr", shape: Shape::RR };

    fn src(&self) -> ValueId {
        self.src
    }

    fn old(&self) -> Option<ValueId> {
        self.old
    }

    fn rd(&self) -> Gpr {
        self.rd
    }

    fn enc(&self) -> EncVariant {
        self.enc
    }

    fn build(src: ValueId, old: Option<ValueId>, _mem: Mem, _imm: i64, rd: Gpr, _size: Size, enc: EncVariant) -> Self {
        Self { src: src, old: old, enc: enc, rd: rd, ..Self::default() }
    }
}

impl<'a> SdmOp<'a> for MovRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        self.mov_args(ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        Self::mov_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovRr {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        Self::mov_asm_parse(ssa, p, &rows)
    }
}

impl AsmPrint for MovRr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        self.mov_asm_print(ssa, &p.sdm_rows())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<MovRr>(&[
            ("mov rax, rcx", &[0x48, 0x89, 0xC8]),
            ("mov r8b, sil", &[0x41, 0x88, 0xF0]),
            ("mov ax, r9w", &[0x66, 0x44, 0x89, 0xC8]),
            ("mov eax, r15d", &[0x44, 0x89, 0xF8]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovRr>(&["mov rax, ecx"]);
    }
}
