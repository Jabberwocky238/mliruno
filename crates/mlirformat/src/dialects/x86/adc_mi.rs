//! `x86.adc_mi`：ADC（内存、立即数），`adc [m], imm`。
//!
//! 编码与共用实现见 `alu.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::alu::{Fields, Form, Shape};
use super::mem::{Addr, Mem};
use super::reg::{Eflags, Size};
use super::sdm::{Decoded, EncVariant, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// ADC：带进位加（内存、立即数）
#[mlir::op(
    "x86.adc_mi",
    generic_only,
    mcfmt = "8: 80 /2 ib | 16: 66 81 /2 iw | 32: 81 /2 id | 64: REX.W 81 /2 id | 16: 66 83 /2 ib | 32: 83 /2 ib | 64: REX.W 83 /2 ib | 8: F0 80 /2 ib | 16: F0 66 81 /2 iw | 32: F0 81 /2 id | 64: F0 REX.W 81 /2 id | 16: F0 66 83 /2 ib | 32: F0 83 /2 ib | 64: F0 REX.W 83 /2 ib",
    op_en = "MI",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AdcMi {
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

const FORM: Form = Form { op: "x86.adc_mi", mnemonic: "adc", shape: Shape::MI, carry: true, compare: false };

impl From<Fields> for AdcMi {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), flags: f.flags, imm: f.imm, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl AdcMi {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), flags: self.flags, imm: self.imm, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for AdcMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for AdcMi {
    const MNEMONICS: &'static [&'static str] = &["adc", "lock"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for AdcMi {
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
        check_asm_mc::<AdcMi>(&[
            ("adc qword ptr [rcx + 4*rdx + 8], 1", &[0x48, 0x83, 0x54, 0x91, 0x08, 0x01]),
            ("adc dword ptr [rax], 1000", &[0x81, 0x10, 0xE8, 0x03, 0x00, 0x00]),
            ("adc byte ptr [rax], -1", &[0x80, 0x10, 0xFF]),
            ("adc word ptr [rbx], 1000", &[0x66, 0x81, 0x13, 0xE8, 0x03]),
            ("adc qword ptr [rip + 16], -128", &[0x48, 0x83, 0x15, 0x10, 0x00, 0x00, 0x00, 0x80]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AdcMi>(&["adc [rax], 1", "adc qword ptr [rax], 2147483648"]);
    }
}

/// 访存事实：读后写内存操作数（宽度同操作宽度）
impl crate::MemAccess for AdcMi {
    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), true, true))
    }
}
