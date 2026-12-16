//! `x86.sbb_mi`：SBB（内存、立即数），`sbb [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Eflags, Size};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// SBB：带借位减（内存、立即数）
#[mlir::op(
    "x86.sbb_mi",
    generic_only,
    mcfmt = "8: 80 /3 ib | 16: 66 81 /3 iw | 32: 81 /3 id | 64: REX.W 81 /3 id | 16: 66 83 /3 ib | 32: 83 /3 ib | 64: REX.W 83 /3 ib | 8: F0 80 /3 ib | 16: F0 66 81 /3 iw | 32: F0 81 /3 id | 64: F0 REX.W 81 /3 id | 16: F0 66 83 /3 ib | 32: F0 83 /3 ib | 64: F0 REX.W 83 /3 ib",
    op_en = "MI",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct SbbMi {
    /// 内存操作数的基址（64 位寄存器）
    pub base: Option<ValueId>,
    /// 内存操作数的变址（64 位寄存器）
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 读入的条件标志（进位）
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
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

const FORM: Form = Form { op: "x86.sbb_mi", mnemonic: "sbb", shape: Shape::MI, carry: true, compare: false };

impl From<Fields> for SbbMi {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), flags: f.flags, imm: f.imm, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl SbbMi {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), flags: self.flags, imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for SbbMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for SbbMi {
    const MNEMONICS: &'static [&'static str] = &["sbb", "lock"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for SbbMi {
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
        check_asm_mc::<SbbMi>(&[
            ("sbb qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x5C, 0x91, 0x08, 0x01]),
            ("sbb dword ptr [rax], 1000", &[0x81, 0x18, 0xE8, 0x03, 0x00, 0x00]),
            ("sbb byte ptr [rax], -1", &[0x80, 0x18, 0xFF]),
            ("sbb word ptr [rbx], 1000", &[0x66, 0x81, 0x1B, 0xE8, 0x03]),
            ("sbb qword ptr [rip + 16], -128", &[0x48, 0x83, 0x1D, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SbbMi>(&["sbb [rax], 1", "sbb qword ptr [rax], 2147483648"]);
    }
}

/// 访存事实：读后写内存操作数（宽度同操作宽度）
impl crate::MemAccess for SbbMi {
    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), true, true))
    }
}
