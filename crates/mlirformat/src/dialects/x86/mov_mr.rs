//! `x86.mov_mr`：MOV（内存、寄存器），`mov [m], r`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::mov::{Form, MovInsn, Shape};
use super::mem::{Addr, Mem};
use super::reg::Size;
#[allow(unused_imports)]
use super::reg::Gpr;
use super::sdm::{self, EncVariant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, SdmSrc};

/// MOV：传送（内存、寄存器）
#[mlir::op(
    "x86.mov_mr",
    traits(CustomMemAccess)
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

// 没有 custom 形式
impl crate::IRParse<'_> for MovMr {}

impl crate::IRPrint for MovMr {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl MovInsn for MovMr {
    const FORM: Form = Form { op: "x86.mov_mr", shape: Shape::MR };

    fn src(&self) -> ValueId {
        self.src
    }

    fn mem(&self) -> Mem {
        Mem::of(self.base, self.index, &self.addr)
    }

    fn size(&self) -> Size {
        self.size
    }

    fn enc(&self) -> EncVariant {
        self.enc
    }

    fn build(src: ValueId, _old: Option<ValueId>, mem: Mem, _imm: i64, _rd: Gpr, size: Size, enc: EncVariant) -> Self {
        Self { base: mem.base, index: mem.index, addr: mem.addr(), src: src, size: size, enc: enc, ..Self::default() }
    }
}

impl MCPrint for MovMr {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&self.mov_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for MovMr {
    const MATCH: &'static [(u64, u64)] = &[];
    const VARLEN: Option<SdmSrc> = Some(SdmSrc::new("x86.mov_mr", "8: 88 /r (MR) | 16: 66 89 /r (MR) | 32: 89 /r (MR) | 64: REX.W 89 /r (MR)", None));

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(p)?;
        Self::mov_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovMr {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        Self::mov_asm_parse(ssa, p, &rows)
    }
}

impl AsmPrint for MovMr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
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

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), false, true))
    }
}
