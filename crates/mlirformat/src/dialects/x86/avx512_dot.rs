//! 上游 MLIR x86 方言的 `x86.avx512.dot`：AVX512-BF16 `vdpbf16ps`：bf16 两个一组点积累加到 f32。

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
    "x86.avx512.dot",
    generic_when = Self::reg_form,
    format = "$src `,` $a `,` $b attr-dict `:` type($a) `->` type($src)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(src, dst), AllTypesMatch(a, b))
)]
#[derive(PartialEq)]
pub struct DotBF16Op {
    pub src: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，AVX512-BF16 `EVEX.128/256/512.F3.0F38.W0 52 /r`（RVM，结果寄存器同时是累加的 `src`） ----

const FORM: VForm = VForm {
    op: "x86.avx512.dot",
    mnemonic: "vdpbf16ps",
    evex: true,
    map: M0F38,
    pp: PF3,
    w: Some(false),
    opcode: 0x52,
    imm: None,
    tied: true,
    rmv: false,
    variants: &[Variant { l: 0, dst: Class::V(VecWidth::X, Some(Elem::F32)), vvvv: Some(Class::V(VecWidth::X, Some(Elem::Bf16))), rm: Some(Class::V(VecWidth::X, Some(Elem::Bf16))) }, Variant { l: 1, dst: Class::V(VecWidth::Y, Some(Elem::F32)), vvvv: Some(Class::V(VecWidth::Y, Some(Elem::Bf16))), rm: Some(Class::V(VecWidth::Y, Some(Elem::Bf16))) }, Variant { l: 2, dst: Class::V(VecWidth::Z, Some(Elem::F32)), vvvv: Some(Class::V(VecWidth::Z, Some(Elem::Bf16))), rm: Some(Class::V(VecWidth::Z, Some(Elem::Bf16))) }],
};

impl DotBF16Op {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    fn vops(&self) -> VOps {
        VOps { acc: self.src, v: self.a, rm: self.b, dst: self.dst, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { src: o.acc, a: o.v, b: o.rm, dst: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for DotBF16Op {
    const MNEMONICS: &'static [&'static str] = &["vdpbf16ps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for DotBF16Op {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for DotBF16Op {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for DotBF16Op {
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
        check_asm_mc_plain::<DotBF16Op>(&[
            ("vdpbf16ps zmm0, zmm1, zmm2", &[0x62, 0xF2, 0x76, 0x48, 0x52, 0xC2]),
            ("vdpbf16ps ymm16, ymm17, ymm31", &[0x62, 0x82, 0x76, 0x20, 0x52, 0xC7]),
            ("vdpbf16ps xmm3, xmm4, xmm5", &[0x62, 0xF2, 0x5E, 0x08, 0x52, 0xDD]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<DotBF16Op>(&["vdpbf16ps zmm0, ymm1, zmm2"]);
    }
}
