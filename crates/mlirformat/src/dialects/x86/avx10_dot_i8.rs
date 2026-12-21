//! 上游 MLIR x86 方言的 `x86.avx10.dot.i8`：AVX10.2 `vpdpbssd`（512 位）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF2, VForm, VOps, Variant};
use super::vreg::{Elem, VecWidth};

#[mlir::op(
    "x86.avx10.dot.i8",
    generic_when = Self::reg_form,
    format = "$w `,` $a `,` $b attr-dict `:` type($a) `->` type($w)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(w, dst), AllTypesMatch(a, b))
)]
#[derive(PartialEq)]
pub struct AVX10DotInt8Op {
    pub w: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，`EVEX.512.F2.0F38.W0 50 /r`（RVM，结果寄存器同时是累加的 `w`） ----

const FORM: VForm = VForm {
    op: "x86.avx10.dot.i8",
    mnemonic: "vpdpbssd",
    evex: true,
    map: M0F38,
    pp: PF2,
    w: Some(false),
    opcode: 0x50,
    imm: None,
    tied: true,
    rmv: false,
    variants: &[Variant { l: 2, dst: Class::V(VecWidth::Z, Some(Elem::I32)), vvvv: Some(Class::V(VecWidth::Z, Some(Elem::I8))), rm: Some(Class::V(VecWidth::Z, Some(Elem::I8))) }],
};

impl AVX10DotInt8Op {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    fn vops(&self) -> VOps {
        VOps { acc: self.w, v: self.a, rm: self.b, dst: self.dst, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { w: o.acc, a: o.v, b: o.rm, dst: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for AVX10DotInt8Op {
    const MNEMONICS: &'static [&'static str] = &["vpdpbssd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for AVX10DotInt8Op {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for AVX10DotInt8Op {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for AVX10DotInt8Op {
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
        check_asm_mc_plain::<AVX10DotInt8Op>(&[
            ("vpdpbssd zmm0, zmm1, zmm2", &[0x62, 0xF2, 0x77, 0x48, 0x50, 0xC2]),
            ("vpdpbssd zmm16, zmm17, zmm31", &[0x62, 0x82, 0x77, 0x40, 0x50, 0xC7]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<AVX10DotInt8Op>(&["vpdpbssd ymm0, ymm1, ymm2", "vpdpbssd zmm0, zmm1, zmm32"]);
    }
}
