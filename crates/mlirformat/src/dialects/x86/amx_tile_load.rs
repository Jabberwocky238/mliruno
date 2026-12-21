//! 上游 MLIR x86 方言的 `x86.amx.tile_load`：AMX `tileloadd`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF2, VForm, VOps, Variant};

#[mlir::op(
    "x86.amx.tile_load",
    generic_when = Self::reg_form,
    format = "$base `[` $indices `]` (`,` $stride^)? attr-dict `:` type($base) `into` qualified(type($res))",
    traits(AttrSizedOperandSegments, X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct TileLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(is = index)]
    pub stride: Option<ValueId>,
    pub res: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AMX-TILE `VEX.128.F2.0F38.W0 4B !(11):rrr:100`（RM，sibmem）：`tileloadd tmm, [base + stride]`。
// 寄存器形式里 `base` 是地址寄存器、`indices` 为空（地址已算好）、`stride` 是步长寄存器。

const FORM: VForm = VForm {
    op: "x86.amx.tile_load",
    mnemonic: "tileloadd",
    evex: false,
    map: M0F38,
    pp: PF2,
    w: Some(false),
    opcode: 0x4B,
    imm: None,
    tied: false,
    rmv: false,
    variants: &[Variant { l: 0, dst: Class::T(None), vvvv: None, rm: Some(Class::Sib) }],
};

impl TileLoadOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.res))
    }

    fn vops(&self) -> Result<VOps, PrintError> {
        match (self.indices.is_empty(), self.stride) {
            (true, Some(stride)) => Ok(VOps { rm: self.base, idx: stride, dst: self.res, ..VOps::default() }),
            _ => Err(PrintError::new("x86.amx.tile_load: 寄存器形式须没有下标、带步长（地址已算好）")),
        }
    }

    fn from_vops(o: VOps) -> Self {
        Self { base: o.rm, indices: alloc::vec::Vec::new(), stride: Some(o.idx), res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileLoadOp {
    const MNEMONICS: &'static [&'static str] = &["tileloadd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for TileLoadOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.vops()?, ssa)
    }
}

impl<'a> MCParse<'a> for TileLoadOp {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for TileLoadOp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.vops()?, ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<TileLoadOp>(&[
            ("tileloadd tmm1, [rax + rcx]", &[0xC4, 0xE2, 0x7B, 0x4B, 0x0C, 0x08]),
            ("tileloadd tmm3, [r8 + r9]", &[0xC4, 0x82, 0x7B, 0x4B, 0x1C, 0x08]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<TileLoadOp>(&["tileloadd tmm1, [rax]", "tileloadd tmm1, [rax + rcx*2]", "tileloadd tmm1, [eax + ecx]"]);
    }
}
