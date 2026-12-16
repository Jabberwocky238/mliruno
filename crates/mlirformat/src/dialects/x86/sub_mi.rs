//! `x86.sub_mi`：SUB（内存、立即数），`sub [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Eflags, Size};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// SUB：减（内存、立即数）
#[mlir::op(
    "x86.sub_mi",
    generic_only,
    mcfmt = "8: 80 /5 ib | 16: 66 81 /5 iw | 32: 81 /5 id | 64: REX.W 81 /5 id | 16: 66 83 /5 ib | 32: 83 /5 ib | 64: REX.W 83 /5 ib | 8: F0 80 /5 ib | 16: F0 66 81 /5 iw | 32: F0 81 /5 id | 64: F0 REX.W 81 /5 id | 16: F0 66 83 /5 ib | 32: F0 83 /5 ib | 64: F0 REX.W 83 /5 ib",
    op_en = "MI",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct SubMi {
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
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const FORM: Form = Form { op: "x86.sub_mi", mnemonic: "sub", shape: Shape::MI, carry: false, compare: false };

impl From<Fields> for SubMi {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), imm: f.imm, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl SubMi {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for SubMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for SubMi {
    const MNEMONICS: &'static [&'static str] = &["sub", "lock"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for SubMi {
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
        check_asm_mc::<SubMi>(&[
            ("sub qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x6C, 0x91, 0x08, 0x01]),
            ("sub dword ptr [rax], 1000", &[0x81, 0x28, 0xE8, 0x03, 0x00, 0x00]),
            ("sub byte ptr [rax], -1", &[0x80, 0x28, 0xFF]),
            ("sub word ptr [rbx], 1000", &[0x66, 0x81, 0x2B, 0xE8, 0x03]),
            ("sub qword ptr [rip + 16], -128", &[0x48, 0x83, 0x2D, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubMi>(&["sub [rax], 1", "sub qword ptr [rax], 2147483648"]);
    }
}

/// 访存事实：读后写内存操作数（宽度同操作宽度）
impl crate::MemAccess for SubMi {
    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), true, true))
    }
}
