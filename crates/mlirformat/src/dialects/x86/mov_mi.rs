//! `x86.mov_mi`：MOV（内存、立即数），`mov [m], imm`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::mov::{Form, MovInsn, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Gpr, Size};
use super::sdm::{self, EncVariant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, SdmSrc};

/// MOV：传送（内存、立即数）
#[mlir::op(
    "x86.mov_mi",
    traits(CustomMemAccess)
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

// 没有 custom 形式
impl crate::IRParse<'_> for MovMi {}

impl crate::IRPrint for MovMi {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl MovInsn for MovMi {
    const FORM: Form = Form { op: "x86.mov_mi", shape: Shape::MI };

    fn mem(&self) -> Mem {
        Mem::of(self.base, self.index, &self.addr)
    }

    fn imm(&self) -> i64 {
        self.imm
    }

    fn size(&self) -> Size {
        self.size
    }

    fn enc(&self) -> EncVariant {
        self.enc
    }

    fn build(_src: ValueId, _old: Option<ValueId>, mem: Mem, imm: i64, _rd: Gpr, size: Size, enc: EncVariant) -> Self {
        Self { base: mem.base, index: mem.index, addr: mem.addr(), imm: imm, size: size, enc: enc, ..Self::default() }
    }
}

impl MCPrint for MovMi {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&self.mov_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for MovMi {
    const MATCH: &'static [(u64, u64)] = &[];
    const VARLEN: Option<SdmSrc> = Some(SdmSrc::new("x86.mov_mi", "8: C6 /0 ib (MI) | 16: 66 C7 /0 iw (MI) | 32: C7 /0 id (MI) | 64: REX.W C7 /0 id (MI)", None));

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(p)?;
        Self::mov_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovMi {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        Self::mov_asm_parse(ssa, p, &rows)
    }
}

impl AsmPrint for MovMi {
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

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), false, true))
    }
}
