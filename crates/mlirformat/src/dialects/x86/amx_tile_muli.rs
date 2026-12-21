//! 上游 MLIR x86 方言的 `x86.amx.tile_muli`：AMX `tdpbssd` / `tdpbsud` / `tdpbusd` / `tdpbuud`（`zext` 标出无符号一侧）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, NP, P66, PF2, PF3, VForm, VOps, Variant};
use super::vreg::Elem;

#[mlir::op(
    "x86.amx.tile_muli",
    generic_when = Self::reg_form,
    format = "$lhs (`zext` $isZextLhs^)? `,` $rhs (`zext` $isZextRhs^)? `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(acc, res))
)]
#[derive(PartialEq)]
pub struct TileMulIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    #[name = "isZextLhs"]
    pub is_zext_lhs: bool,
    #[name = "isZextRhs"]
    pub is_zext_rhs: bool,
    pub res: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 `!x86.tmm<n>`）的身份 ----
//
// AMX-INT8 `VEX.128.<pp>.0F38.W0 5E /r`（RMV）：`tdpb<l><r>d tmm1, tmm2, tmm3`，tmm1 为累加的 `acc`，
// tmm2（ModRM.r/m）为 `lhs`，tmm3（VEX.vvvv）为 `rhs`；`s` / `u` 是两侧的符号，按 pp 区分。

/// 按（`lhs` 无符号，`rhs` 无符号）排：ssd、sud、usd、uud
const FORMS: [VForm; 4] = [form("tdpbssd", PF2), form("tdpbsud", PF3), form("tdpbusd", P66), form("tdpbuud", NP)];

const fn form(mnemonic: &'static str, pp: u8) -> VForm {
    VForm {
        op: "x86.amx.tile_muli",
        mnemonic,
        evex: false,
        map: M0F38,
        pp,
        w: Some(false),
        opcode: 0x5E,
        imm: None,
        tied: true,
        rmv: true,
        variants: &[Variant { l: 0, dst: Class::T(Some(Elem::I32)), vvvv: Some(Class::T(Some(Elem::I8))), rm: Some(Class::T(Some(Elem::I8))) }],
    }
}

impl TileMulIOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.res))
    }

    fn form(&self) -> &'static VForm {
        &FORMS[usize::from(self.is_zext_lhs) << 1 | usize::from(self.is_zext_rhs)]
    }

    fn vops(&self) -> VOps {
        VOps { acc: self.acc, v: self.rhs, rm: self.lhs, dst: self.res, ..VOps::default() }
    }

    fn from_vops(o: VOps, i: usize) -> Self {
        Self { lhs: o.rm, rhs: o.v, acc: o.acc, is_zext_lhs: i & 2 != 0, is_zext_rhs: i & 1 != 0, res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileMulIOp {
    const MNEMONICS: &'static [&'static str] = &["tdpbssd", "tdpbsud", "tdpbusd", "tdpbuud"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let at = p.pos();
        let m = p.word()?;
        let Some(i) = FORMS.iter().position(|f| f.mnemonic == m) else { return p.err("不是 tdpb*d") };
        p.reset(at);
        FORMS[i].asm_parse(ssa, p).map(|o| Self::from_vops(o, i))
    }
}

impl AsmPrint for TileMulIOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        self.form().asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for TileMulIOp {
    const MATCH: &'static [(u64, u64)] = &[FORMS[0].patterns()[0], FORMS[1].patterns()[0], FORMS[2].patterns()[0], FORMS[3].patterns()[0]];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        // pp 在 VEX 第三字节的低 2 位
        let pp = p.peek_bytes().get(2).map_or(0, |b| b & 3);
        let i = FORMS.iter().position(|f| f.pp == pp).unwrap_or(0);
        FORMS[i].mc_parse(ssa, p).map(|o| Self::from_vops(o, i))
    }
}

impl MCPrint for TileMulIOp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.form().mc_print(&self.vops(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<TileMulIOp>(&[
            ("tdpbssd tmm0, tmm1, tmm2", &[0xC4, 0xE2, 0x6B, 0x5E, 0xC1]),
            ("tdpbsud tmm3, tmm4, tmm5", &[0xC4, 0xE2, 0x52, 0x5E, 0xDC]),
            ("tdpbusd tmm6, tmm7, tmm0", &[0xC4, 0xE2, 0x79, 0x5E, 0xF7]),
            ("tdpbuud tmm1, tmm2, tmm3", &[0xC4, 0xE2, 0x60, 0x5E, 0xCA]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<TileMulIOp>(&["tdpbssd tmm0, tmm1", "tdpbssd tmm0, tmm1, xmm2", "tdpbsdd tmm0, tmm1, tmm2"]);
    }
}
