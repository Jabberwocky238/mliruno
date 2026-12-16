//! `x86.cmp_rm`：CMP（寄存器、内存），`cmp r, [m]`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Eflags, Size};
#[allow(unused_imports)]
use super::reg::Gpr;
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CMP：比较（减，只写标志）（寄存器、内存）
#[mlir::op(
    "x86.cmp_rm",
    generic_only,
    mcfmt = "8: 3A /r | 16: 66 3B /r | 32: 3B /r | 64: REX.W 3B /r",
    op_en = "RM",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CmpRm {
    /// 第一个操作数的寄存器的值
    #[dtype(reg = Gpr)]
    pub dst: ValueId,
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 操作宽度
    #[attr]
    pub size: Size,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const FORM: Form = Form { op: "x86.cmp_rm", mnemonic: "cmp", shape: Shape::RM, carry: false, compare: true };

impl From<Fields> for CmpRm {
    fn from(f: Fields) -> Self {
        Self { dst: f.dst, base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl CmpRm {
    fn fields(&self) -> Fields {
        Fields { dst: self.dst, mem: Mem::of(self.base, self.index, &self.addr), size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for CmpRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for CmpRm {
    const MNEMONICS: &'static [&'static str] = &["cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for CmpRm {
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
        check_asm_mc::<CmpRm>(&[
            ("cmp rax, qword ptr [rcx]", &[0x48, 0x3B, 0x01]),
            ("cmp al, byte ptr [rsp + 4*rbx - 8]", &[0x3A, 0x44, 0x9C, 0xF8]),
            ("cmp cx, word ptr [r13]", &[0x66, 0x41, 0x3B, 0x4D, 0x00]),
            ("cmp r8d, dword ptr [rbp + 128]", &[0x44, 0x3B, 0x85, 0x80, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CmpRm>(&["cmp rax, dword ptr [rcx]", "cmp rax, [cx]"]);
    }
}

/// 访存事实：读内存操作数（宽度同操作宽度）
impl crate::MemAccess for CmpRm {
    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), true, false))
    }
}
