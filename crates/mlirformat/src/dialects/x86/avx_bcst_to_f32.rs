//! 上游 MLIR x86 方言的 `x86.avx.bcst_to_f32.packed`：AVX-NE-CONVERT `vbcstnebf162ps` / `vbcstnesh2ps`：从内存广播一个 bf16 / f16 并转成 f32。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError};
use mlircontext::Context;

use super::vex::{Class, M0F38, P66, PF3, VForm, VOps, Variant};
use super::vreg::{Elem, VecWidth, ptr_elem};

#[mlir::op(
    "x86.avx.bcst_to_f32.packed",
    generic_when = Self::reg_form,
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    traits(X86IntrinsicOp)
)]
#[derive(PartialEq)]
pub struct BcstToPackedF32Op {
    pub a: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AVX-NE-CONVERT `VEX.128/256.F3.0F38.W0 B1 !(11):rrr:bbb`（bf16）/ `VEX.128/256.66.0F38.W0 B1`（f16），RM：一个 16 位数广播成 f32。
// 地址寄存器带的被指向元素类型（`!x86.r64<n, bf16>` / `!x86.r64<n, f16>`）选指令。

const FORMS: [VForm; 2] = [form("vbcstnebf162ps", PF3, Elem::Bf16), form("vbcstnesh2ps", P66, Elem::F16)];

const fn form(mnemonic: &'static str, pp: u8, elem: Elem) -> VForm {
    VForm {
        op: "x86.avx.bcst_to_f32.packed",
        mnemonic,
        evex: false,
        map: M0F38,
        pp,
        w: Some(false),
        opcode: 0xB1,
        imm: None,
        tied: false,
        rmv: false,
        variants: match elem {
            Elem::Bf16 => &[Variant { l: 0, dst: Class::V(VecWidth::X, Some(Elem::F32)), vvvv: None, rm: Some(Class::Mem("word ptr", Some(Elem::Bf16))) }, Variant { l: 1, dst: Class::V(VecWidth::Y, Some(Elem::F32)), vvvv: None, rm: Some(Class::Mem("word ptr", Some(Elem::Bf16))) }],
            _ => &[Variant { l: 0, dst: Class::V(VecWidth::X, Some(Elem::F32)), vvvv: None, rm: Some(Class::Mem("word ptr", Some(Elem::F16))) }, Variant { l: 1, dst: Class::V(VecWidth::Y, Some(Elem::F32)), vvvv: None, rm: Some(Class::Mem("word ptr", Some(Elem::F16))) }],
        },
    }
}

impl BcstToPackedF32Op {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    /// 按地址寄存器带的元素类型选指令
    fn form(&self, ssa: &SsaCfg<'_>) -> Result<&'static VForm, PrintError> {
        match ptr_elem(ssa.value(self.a).ty()) {
            Some(Elem::Bf16) => Ok(&FORMS[0]),
            Some(Elem::F16) => Ok(&FORMS[1]),
            _ => Err(PrintError::new(format!("x86.avx.bcst_to_f32.packed: 地址 {} 没带 bf16 / f16 元素类型", ssa.value(self.a).ty()))),
        }
    }

    fn vops(&self) -> VOps {
        VOps { rm: self.a, dst: self.dst, ..VOps::default() }
    }

    fn from_vops(o: VOps) -> Self {
        Self { a: o.rm, dst: o.dst, ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for BcstToPackedF32Op {
    const MNEMONICS: &'static [&'static str] = &["vbcstnebf162ps", "vbcstnesh2ps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let at = p.pos();
        let m = p.word()?;
        let Some(i) = FORMS.iter().position(|f| f.mnemonic == m) else { return p.err("不是 vbcstnebf162ps / vbcstnesh2ps") };
        p.reset(at);
        FORMS[i].asm_parse(ssa, p).map(Self::from_vops)
    }
}

impl AsmPrint for BcstToPackedF32Op {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        self.form(ssa)?.asm_print(&self.vops(), ssa)
    }
}

impl<'a> MCParse<'a> for BcstToPackedF32Op {
    const MATCH: &'static [(u64, u64)] = &[FORMS[0].patterns()[0], FORMS[1].patterns()[0]];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        // pp 在 VEX 第三字节（C4）或第二字节（C5）的低 2 位
        let b = p.peek_bytes();
        let pp = match b.first() {
            Some(0xC5) => b.get(1),
            _ => b.get(2),
        }
        .map_or(0, |b| b & 3);
        let Some(f) = FORMS.iter().find(|f| f.pp == pp) else { return p.err("不是 vbcstnebf162ps / vbcstnesh2ps 的编码") };
        f.mc_parse(ssa, p).map(Self::from_vops)
    }
}

impl MCPrint for BcstToPackedF32Op {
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
        check_asm_mc_plain::<BcstToPackedF32Op>(&[
            ("vbcstnebf162ps ymm1, word ptr [rax]", &[0xC4, 0xE2, 0x7E, 0xB1, 0x08]),
            ("vbcstnesh2ps xmm2, word ptr [r9]", &[0xC4, 0xC2, 0x79, 0xB1, 0x11]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<BcstToPackedF32Op>(&["vbcstnebf162ps ymm1, [rax]", "vbcstnebf162ps ymm1, word ptr [eax]", "vbcstnebf162ps zmm1, word ptr [rax]"]);
    }
}
