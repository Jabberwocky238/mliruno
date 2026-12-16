//! `x86.mov_mr`：MOV（内存、寄存器），`mov [m], r`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::mov::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::Size;
#[allow(unused_imports)]
use super::reg::Gpr;
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// MOV：传送（内存、寄存器）
#[mlir::op(
    "x86.mov_mr",
    generic_only,
    mcfmt = "8: 88 /r | 16: 66 89 /r | 32: 89 /r | 64: REX.W 89 /r",
    op_en = "MR",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct MovMr {
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 源寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
    /// 操作宽度
    #[attr]
    pub size: Size,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const FORM: Form = Form { op: "x86.mov_mr", shape: Shape::MR };

impl From<Fields> for MovMr {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), src: f.src, size: f.size, enc: f.enc, ..Self::default() }
    }
}

impl MovMr {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), src: self.src, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for MovMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for MovMr {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for MovMr {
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
        check_asm_mc::<MovMr>(&[
            ("mov qword ptr [rsp + 8], rax", &[0x48, 0x89, 0x44, 0x24, 0x08]),
            ("mov byte ptr [rbp - 1], sil", &[0x40, 0x88, 0x75, 0xFF]),
            ("mov word ptr [rax], r8w", &[0x66, 0x44, 0x89, 0x00]),
            ("mov dword ptr [4*rcx], eax", &[0x89, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovMr>(&["mov dword ptr [rcx], rax"]);
    }
}

/// 访存事实：写内存操作数（宽度同操作宽度）
impl crate::MemAccess for MovMr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), false, true))
    }
}
