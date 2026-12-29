//! `x86.mov_rm`：MOV（寄存器、内存），`mov r, [m]`。
//!
//! 编码与共用实现见 `mov.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::mov::{Form, MovInsn, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Gpr, Size};
use super::sdm::{self, EncVariant};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, SdmSrc};

/// MOV：传送（寄存器、内存）
#[mlir::op(
    "x86.mov_rm",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct MovRm {
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 8 / 16 位写时目的寄存器的旧值
    pub old: Option<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器（位宽即操作宽度）
    #[dtype]
    pub rd: Gpr,
}

// 没有 custom 形式
impl crate::IRParse<'_> for MovRm {}

impl crate::IRPrint for MovRm {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

impl MovInsn for MovRm {
    const FORM: Form = Form { op: "x86.mov_rm", shape: Shape::RM };

    fn old(&self) -> Option<ValueId> {
        self.old
    }

    fn mem(&self) -> Mem {
        Mem::of(self.base, self.index, &self.addr)
    }

    fn rd(&self) -> Gpr {
        self.rd
    }

    fn enc(&self) -> EncVariant {
        self.enc
    }

    fn build(_src: ValueId, old: Option<ValueId>, mem: Mem, _imm: i64, rd: Gpr, _size: Size, enc: EncVariant) -> Self {
        Self { base: mem.base, index: mem.index, addr: mem.addr(), old: old, enc: enc, rd: rd, ..Self::default() }
    }
}

impl MCPrint for MovRm {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&self.mov_args(ssa)?, out)
    }
}

impl<'a> MCParse<'a> for MovRm {
    const MATCH: &'static [(u64, u64)] = &[];
    const VARLEN: Option<SdmSrc> = Some(SdmSrc::new("x86.mov_rm", "8: 8A /r (RM) | 16: 66 8B /r (RM) | 32: 8B /r (RM) | 64: REX.W 8B /r (RM)", None));

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(p)?;
        Self::mov_from_sdm(d, ssa, p)
    }
}

impl<'a> AsmParse<'a> for MovRm {
    const MNEMONICS: &'static [&'static str] = &["mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        Self::mov_asm_parse(ssa, p, &rows)
    }
}

impl AsmPrint for MovRm {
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
        check_asm_mc::<MovRm>(&[
            ("mov rax, qword ptr [rsp + 8]", &[0x48, 0x8B, 0x44, 0x24, 0x08]),
            ("mov al, byte ptr [rdi]", &[0x8A, 0x07]),
            ("mov r9w, word ptr [rax + 2*rcx]", &[0x66, 0x44, 0x8B, 0x0C, 0x48]),
            ("mov ecx, dword ptr [rip + 16]", &[0x8B, 0x0D, 0x10, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<MovRm>(&["mov rax, dword ptr [rcx]"]);
    }
}

/// 访存事实：读内存操作数（宽度同操作宽度）
impl crate::MemAccess for MovRm {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.rd.size.bytes(), true, false))
    }
}
