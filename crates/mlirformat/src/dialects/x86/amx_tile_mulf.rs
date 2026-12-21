//! 上游 MLIR x86 方言的 `x86.amx.tile_mulf`：AMX `tdpbf16ps` / `tdpfp16ps` / `tdpbf8ps` …。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError, Reg};
use mlircontext::Context;

use super::vex::{Class, M0F38, PF2, PF3, VForm, VOps, Variant};
use super::vreg::{Elem, Tmm};

#[mlir::op(
    "x86.amx.tile_mulf",
    generic_when = Self::reg_form,
    format = "$lhs `,` $rhs `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(acc, res))
)]
#[derive(PartialEq)]
pub struct TileMulFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    pub res: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后（operand 为 `!x86.tmm<n, ..>`）的身份 ----
//
// `VEX.128.<pp>.0F38.W0 5C /r`（RMV）：`tdpbf16ps`（AMX-BF16，F3）/ `tdpfp16ps`（AMX-FP16，F2），
// tmm1 为累加的 `acc`，tmm2（ModRM.r/m）为 `lhs`，tmm3（VEX.vvvv）为 `rhs`；按 `lhs` 寄存器带的元素类型选指令。

/// bf16、f16
const FORMS: [VForm; 2] = [form("tdpbf16ps", PF3, Elem::Bf16), form("tdpfp16ps", PF2, Elem::F16)];

const fn form(mnemonic: &'static str, pp: u8, elem: Elem) -> VForm {
    VForm {
        op: "x86.amx.tile_mulf",
        mnemonic,
        evex: false,
        map: M0F38,
        pp,
        w: Some(false),
        opcode: 0x5C,
        imm: None,
        tied: true,
        rmv: true,
        variants: match elem {
            Elem::Bf16 => &[Variant { l: 0, dst: Class::T(Some(Elem::F32)), vvvv: Some(Class::T(Some(Elem::Bf16))), rm: Some(Class::T(Some(Elem::Bf16))) }],
            _ => &[Variant { l: 0, dst: Class::T(Some(Elem::F32)), vvvv: Some(Class::T(Some(Elem::F16))), rm: Some(Class::T(Some(Elem::F16))) }],
        },
    }
}

impl TileMulFOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式（custom 格式写不出各值的寄存器）
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.res))
    }

    /// 按 `lhs` 的元素类型选指令
    fn form(&self, ssa: &SsaCfg<'_>) -> Result<&'static VForm, PrintError> {
        match Tmm::from_type(ssa.value(self.lhs).ty()).ok().and_then(|t| t.elem) {
            Some(Elem::Bf16) => Ok(&FORMS[0]),
            Some(Elem::F16) => Ok(&FORMS[1]),
            _ => Err(PrintError::new(format!("x86.amx.tile_mulf: lhs 的类型 {} 不是带 bf16 / f16 元素类型的 tile 寄存器", ssa.value(self.lhs).ty()))),
        }
    }

    fn vops(&self) -> VOps {
        VOps { acc: self.acc, v: self.rhs, rm: self.lhs, dst: self.res, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { lhs: o.rm, rhs: o.v, acc: o.acc, res: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for TileMulFOp {
    const MNEMONICS: &'static [&'static str] = &["tdpbf16ps", "tdpfp16ps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let at = p.pos();
        let m = p.word()?;
        let Some(i) = FORMS.iter().position(|f| f.mnemonic == m) else { return p.err("不是 tdpbf16ps / tdpfp16ps") };
        p.reset(at);
        FORMS[i].asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for TileMulFOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        self.form(ssa)?.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for TileMulFOp {
    const MATCH: &'static [(u64, u64)] = &[FORMS[0].patterns()[0], FORMS[1].patterns()[0]];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        // pp 在 VEX 第三字节的低 2 位
        let pp = p.peek_bytes().get(2).map_or(0, |b| b & 3);
        let Some(f) = FORMS.iter().find(|f| f.pp == pp) else { return p.err("不是 tdpbf16ps / tdpfp16ps 的编码") };
        f.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for TileMulFOp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.form(ssa)?.mc_print(&self.vops(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<TileMulFOp>(&[
            ("tdpbf16ps tmm0, tmm1, tmm2", &[0xC4, 0xE2, 0x6A, 0x5C, 0xC1]),
            ("tdpfp16ps tmm3, tmm4, tmm5", &[0xC4, 0xE2, 0x53, 0x5C, 0xDC]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<TileMulFOp>(&["tdpbf16ps tmm0, tmm1", "tdpbf16ps tmm0, tmm1, ymm2"]);
    }
}
