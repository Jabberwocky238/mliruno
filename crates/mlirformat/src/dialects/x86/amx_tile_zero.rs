//! 上游 MLIR x86 方言的 `x86.amx.tile_zero`：AMX `tilezero`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF2, VForm, VOps, Variant};

#[mlir::op(
    "x86.amx.tile_zero",
    generic_when = Self::reg_form,
    format = "attr-dict `:` qualified(type($res))",
    traits(X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct TileZeroOp {
    pub res: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 x86 寄存器类型）的身份，AMX-TILE `VEX.128.F2.0F38.W0 49 11:rrr:000` ----

const FORM: VForm = VForm {
    op: "x86.amx.tile_zero",
    mnemonic: "tilezero",
    evex: false,
    map: M0F38,
    pp: PF2,
    w: Some(false),
    opcode: 0x49,
    imm: None,
    tied: false,
    rmv: false,
    variants: &[Variant { l: 0, dst: Class::T(None), vvvv: None, rm: None }],
};

impl TileZeroOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.res))
    }

    fn vops(&self) -> VOps {
        VOps { dst: self.res, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileZeroOp {
    const MNEMONICS: &'static [&'static str] = &["tilezero"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for TileZeroOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for TileZeroOp {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for TileZeroOp {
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
        check_asm_mc_plain::<TileZeroOp>(&[
            ("tilezero tmm0", &[0xC4, 0xE2, 0x7B, 0x49, 0xC0]),
            ("tilezero tmm7", &[0xC4, 0xE2, 0x7B, 0x49, 0xF8]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<TileZeroOp>(&["tilezero tmm8", "tilezero xmm0"]);
    }
}
