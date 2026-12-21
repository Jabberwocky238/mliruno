//! 上游 MLIR x86 方言的 `x86.avx512.cvt.packed.f32_to_bf16`：AVX512-BF16 `vcvtneps2bf16`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF3, VForm, VOps, Variant};
use super::vreg::{Elem, VecWidth};

#[mlir::op(
    "x86.avx512.cvt.packed.f32_to_bf16",
    generic_when = Self::reg_form,
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct CvtPackedF32ToBF16Op {
    pub a: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，AVX512-BF16 `EVEX.256/512.F3.0F38.W0 72 /r`（RM；结果宽度是源的一半） ----

const FORM: VForm = VForm {
    op: "x86.avx512.cvt.packed.f32_to_bf16",
    mnemonic: "vcvtneps2bf16",
    evex: true,
    map: M0F38,
    pp: PF3,
    w: Some(false),
    opcode: 0x72,
    imm: None,
    tied: false,
    rmv: false,
    variants: &[Variant { l: 1, dst: Class::V(VecWidth::X, Some(Elem::Bf16)), vvvv: None, rm: Some(Class::V(VecWidth::Y, Some(Elem::F32))) }, Variant { l: 2, dst: Class::V(VecWidth::Y, Some(Elem::Bf16)), vvvv: None, rm: Some(Class::V(VecWidth::Z, Some(Elem::F32))) }],
};

impl CvtPackedF32ToBF16Op {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    fn vops(&self) -> VOps {
        VOps { rm: self.a, dst: self.dst, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { a: o.rm, dst: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for CvtPackedF32ToBF16Op {
    const MNEMONICS: &'static [&'static str] = &["vcvtneps2bf16"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for CvtPackedF32ToBF16Op {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for CvtPackedF32ToBF16Op {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for CvtPackedF32ToBF16Op {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.vops(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<CvtPackedF32ToBF16Op>(&[
            ("vcvtneps2bf16 xmm0, ymm1", &[0x62, 0xF2, 0x7E, 0x28, 0x72, 0xC1]),
            ("vcvtneps2bf16 ymm20, zmm21", &[0x62, 0xA2, 0x7E, 0x48, 0x72, 0xE5]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<CvtPackedF32ToBF16Op>(&["vcvtneps2bf16 ymm0, ymm1"]);
    }
}
