//! 上游 MLIR x86 方言的 `x86.amx.tile_zero`：AMX `tilezero`。

#[allow(unused_imports)]
use mlircontext::{StaticSingleAssignment, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF2, VForm, VOps, Variant};

#[mlir::op(
    "x86.amx.tile_zero",
    format = "attr-dict `:` qualified(type($res))"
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
    fn vops(&self) -> VOps {
        VOps { dst: self.res, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileZeroOp {
    const MNEMONICS: &'static [&'static str] = &["tilezero"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for TileZeroOp {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for TileZeroOp {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for TileZeroOp {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
