//! 上游 MLIR x86 方言的 `x86.avx.intr.dot`：AVX `vdpps`：8 × f32 两两 128 位一组的点积。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F3A, P66, VForm, VOps, Variant};
use super::vreg::{Elem, VecWidth};

#[mlir::op(
    "x86.avx.intr.dot",
    generic_when = Self::reg_form,
    format = "$a `,` $b attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct DotOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，`VEX.256.66.0F3A.WIG 40 /r ib`（RVMI，立即数固定 0xFF） ----

const FORM: VForm = VForm {
    op: "x86.avx.intr.dot",
    mnemonic: "vdpps",
    evex: false,
    map: M0F3A,
    pp: P66,
    w: None,
    opcode: 0x40,
    imm: Some(0xFF),
    tied: false,
    rmv: false,
    variants: &[Variant { l: 1, dst: Class::V(VecWidth::Y, Some(Elem::F32)), vvvv: Some(Class::V(VecWidth::Y, Some(Elem::F32))), rm: Some(Class::V(VecWidth::Y, Some(Elem::F32))) }],
};

impl DotOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.res))
    }

    fn vops(&self) -> VOps {
        VOps { v: self.a, rm: self.b, dst: self.res, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { a: o.v, b: o.rm, res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for DotOp {
    const MNEMONICS: &'static [&'static str] = &["vdpps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for DotOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for DotOp {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for DotOp {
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
        check_asm_mc_plain::<DotOp>(&[
            ("vdpps ymm0, ymm1, ymm2, 255", &[0xC4, 0xE3, 0x75, 0x40, 0xC2, 0xFF]),
            ("vdpps ymm10, ymm11, ymm12, 255", &[0xC4, 0x43, 0x25, 0x40, 0xD4, 0xFF]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<DotOp>(&["vdpps ymm0, ymm1, ymm2, 1", "vdpps ymm0, ymm1, ymm2"]);
    }
}
