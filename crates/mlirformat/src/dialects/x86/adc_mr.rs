//! `x86.adc_mr`：ADC（内存、寄存器），`adc [m], r`。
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

/// ADC：带进位加（内存、寄存器）
#[mlir::op(
    "x86.adc_mr",
    generic_only,
    mcfmt = "8: 10 /r | 16: 66 11 /r | 32: 11 /r | 64: REX.W 11 /r | 8: F0 10 /r | 16: F0 66 11 /r | 32: F0 11 /r | 64: F0 REX.W 11 /r",
    op_en = "MR",
    traits(AttrSizedOperandSegments, CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AdcMr {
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
    /// 读入的条件标志（进位）
    #[dtype(reg = Eflags)]
    pub flags: ValueId,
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

const FORM: Form = Form { op: "x86.adc_mr", mnemonic: "adc", shape: Shape::MR, carry: true, compare: false };

impl From<Fields> for AdcMr {
    fn from(f: Fields) -> Self {
        Self { base: f.mem.base, index: f.mem.index, addr: f.mem.addr(), src: f.src, flags: f.flags, size: f.size, enc: f.enc, eflags: Eflags, ..Self::default() }
    }
}

impl AdcMr {
    fn fields(&self) -> Fields {
        Fields { mem: Mem::of(self.base, self.index, &self.addr), src: self.src, flags: self.flags, size: self.size, enc: self.enc, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for AdcMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<super::sdm::Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for AdcMr {
    const MNEMONICS: &'static [&'static str] = &["adc", "lock"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let rows = p.sdm_rows();
        FORM.asm_parse(ssa, p, &rows).map(Self::from)
    }
}

impl AsmPrint for AdcMr {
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
        check_asm_mc::<AdcMr>(&[
            ("adc qword ptr [rcx + 8], rax", &[0x48, 0x11, 0x41, 0x08]),
            ("adc byte ptr [rsp], al", &[0x10, 0x04, 0x24]),
            ("adc dword ptr [r12 + 4*r13 + 4096], r15d", &[0x47, 0x11, 0xBC, 0xAC, 0x00, 0x10, 0x00, 0x00]),
            ("adc word ptr [16], dx", &[0x66, 0x11, 0x14, 0x25, 0x10, 0x00, 0x00, 0x00]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AdcMr>(&["adc dword ptr [rcx], rax"]);
    }
}

/// 访存事实：读后写内存操作数（宽度同操作宽度）
impl crate::MemAccess for AdcMr {
    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(self.addr.accesses(self.base, self.index, self.size.bytes(), true, true))
    }
}
