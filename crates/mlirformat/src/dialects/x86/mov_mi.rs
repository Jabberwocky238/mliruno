//! `x86.mov_mi`：MOV（内存、立即数），`mov [m], imm`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::mov::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::Size;
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// MOV：传送（内存、立即数）
#[mlir::op(
    "x86.mov_mi",
    generic_only,
    mcfmt = "8: C6 /0 ib | 16: 66 C7 /0 iw | 32: C7 /0 id | 64: REX.W C7 /0 id",
    op_en = "MI",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct MovMi {
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 立即数（按位宽符号扩展）
    #[attr]
    pub imm: i64,
    /// 操作宽度
    #[attr]
    pub size: Size,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const FORM: Form = Form { op: "x86.mov_mi", shape: Shape::MI };

impl From<Fields> for MovMi {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), imm: f.imm, size: f.size, enc: f.enc, ..Self::default() }
    }
}

impl MovMi {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for MovMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for MovMi {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for MovMi {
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

/// 访存事实：写内存操作数（宽度同操作宽度）
impl crate::MemAccess for MovMi {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), false, true))
    }
}
