//! 上游 MLIR x86 方言的 `x86.avx.rsqrt`：AVX `vrsqrtps`：8 × f32 的倒数平方根近似。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F, NP, VForm, VOps, Variant};
use super::vreg::{Elem, VecWidth};

#[mlir::op(
    "x86.avx.rsqrt",
    generic_when = Self::reg_form,
    format = "$a attr-dict `:` type($a)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct RsqrtOp {
    pub a: ValueId,
    pub b: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，`VEX.256.0F.WIG 52 /r`（RM） ----

const FORM: VForm = VForm {
    op: "x86.avx.rsqrt",
    mnemonic: "vrsqrtps",
    evex: false,
    map: M0F,
    pp: NP,
    w: None,
    opcode: 0x52,
    imm: None,
    tied: false,
    rmv: false,
    variants: &[Variant { l: 1, dst: Class::V(VecWidth::Y, Some(Elem::F32)), vvvv: None, rm: Some(Class::V(VecWidth::Y, Some(Elem::F32))) }],
};

impl RsqrtOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.b))
    }

    fn vops(&self) -> VOps {
        VOps { rm: self.a, dst: self.b, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { a: o.rm, b: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for RsqrtOp {
    const MNEMONICS: &'static [&'static str] = &["vrsqrtps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for RsqrtOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for RsqrtOp {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for RsqrtOp {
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
        check_asm_mc_plain::<RsqrtOp>(&[
            ("vrsqrtps ymm0, ymm1", &[0xC5, 0xFC, 0x52, 0xC1]),
            ("vrsqrtps ymm8, ymm15", &[0xC4, 0x41, 0x7C, 0x52, 0xC7]),
            ("vrsqrtps ymm1, ymm9", &[0xC4, 0xC1, 0x7C, 0x52, 0xC9]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<RsqrtOp>(&["vrsqrtps xmm0, xmm1", "vrsqrtps ymm0, ymm16", "vrsqrtps ymm0"]);
    }
}
