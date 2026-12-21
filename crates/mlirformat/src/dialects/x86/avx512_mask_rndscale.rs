//! 上游 MLIR x86 方言的 `x86.avx512.mask.rndscale`：AVX-512 `vrndscaleps` / `vrndscalepd`（带写掩码）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError, Reg};
use mlircontext::Context;

use super::enc::Rm;
use super::imm::make_i32;
use crate::ConstQuery;
use mlircontext::ApInt;
use super::vex::{M0F3A, P66, Raw, asm_mask, asm_vreg, decode_exact, evex_pattern, kreg_of, mask_text, vreg_of, vreg_ty};
use super::vreg::{Elem, Kreg, VecWidth, Vreg};
use super::common::asm_int;


use super::lane_bits;

#[mlir::op(
    "x86.avx512.mask.rndscale",
    generic_when = Self::reg_form,
    format = "$src `,` $k `,` $a `,` $imm `,` $rounding attr-dict `:` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(src, a, dst))
)]
#[derive(PartialEq)]
pub struct MaskRndScaleOp {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub k: ValueId,
    pub a: ValueId,
    #[dtype(map(dst, lane_bits))]
    pub imm: ValueId,
    #[dtype(is = i32)]
    pub rounding: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AVX-512F `EVEX.512.66.0F3A.W0 08 /r ib`（`vrndscaleps`）/ `.W1 09`（`vrndscalepd`），RM + imm8，掩码合并：
// `src` 与结果同一寄存器，`k` 在 EVEX.aaa（k0 即不带掩码）。`imm` 编进 imm8；`rounding` 为 4（当前方式）或
// 8（`{sae}`，EVEX.b）。两者在寄存器形式里须是常量（`x86.imm` / `arith.constant`）。按结果的元素类型选指令。

const OP: &str = "x86.avx512.mask.rndscale";

/// （元素类型，助记符，W，opcode）
const FORMS: [(Elem, &str, bool, u8); 2] = [(Elem::F32, "vrndscaleps", false, 0x08), (Elem::F64, "vrndscalepd", true, 0x09)];

/// `rounding` 的取值：当前方式 / 不报异常
const CUR_DIRECTION: i64 = 4;
const NO_EXC: i64 = 8;

impl MaskRndScaleOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    fn raw(&self, ssa: &SsaCfg<'_>) -> Result<(Raw, &'static str), PrintError> {
        let (d, dn) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Some(&(_, m, w, opcode)) = FORMS.iter().find(|f| Some(f.0) == d.elem) else {
            return Err(PrintError::new(format!("{OP}: 结果 {} 没带 f32 / f64 元素类型", ssa.interners().legacy_type(self.dst))));
        };
        if vreg_of(ssa, self.src, OP)?.1 != dn {
            return Err(PrintError::new(format!("{OP}: src 须与结果同一寄存器（合并）")));
        }
        let (a, an) = vreg_of(ssa, self.a, OP)?;
        if a.width != d.width {
            return Err(PrintError::new(format!("{OP}: 源与结果宽度不同")));
        }
        let imm = ssa.const_int(self.imm).and_then(ApInt::as_i64).filter(|v| (0..256).contains(v)).ok_or_else(|| PrintError::new(format!("{OP}: imm 须是 0..256 的常量")))?;
        let sae = match ssa.const_int(self.rounding).and_then(ApInt::as_i64) {
            Some(CUR_DIRECTION) => false,
            Some(NO_EXC) if d.width == VecWidth::Z => true,
            _ => return Err(PrintError::new(format!("{OP}: rounding 须是常量 4，或 512 位时的 8（{{sae}}）"))),
        };
        let k = kreg_of(ssa, self.k, OP)?;
        let l = if sae { 0 } else { d.width as u8 };
        Ok((Raw { evex: true, map: M0F3A, pp: P66, w, l, opcode, reg: dn, rm: Rm::Reg(an), aaa: k, b: sae, imm: Some(imm as u8), ..Raw::default() }, m))
    }

    /// 读到的物理编号建成 op：`src`、`k`、`a` 读寄存器，`imm`、`rounding` 建立即数伪 op
    fn build<'a>(ssa: &mut SsaCfg<'a>, read: &mut impl FnMut(&mut SsaCfg<'a>, u32, mlircontext::Type<'a>) -> ValueId, block: mlircontext::BlockId, d: Vreg, a: Vreg, k: u8, imm: u8, sae: bool) -> Self {
        let src = read(ssa, d.unit(), d.to_type());
        let kr = Kreg { num: Some(k) };
        let k = read(ssa, kr.unit(), kr.to_type());
        let a = read(ssa, a.unit(), a.to_type());
        let imm = make_i32(ssa, block, i64::from(imm));
        let rounding = make_i32(ssa, block, if sae { NO_EXC } else { CUR_DIRECTION });
        Self { src, k, a, imm, rounding, dst: ssa.interners().legacy_ty(&d.to_type()), ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for MaskRndScaleOp {
    const MNEMONICS: &'static [&'static str] = &["vrndscaleps", "vrndscalepd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.1 == m) else { return p.err("不是 vrndscaleps / vrndscalepd") };
        let d = asm_vreg(p, None)?.of(Some(elem));
        let (k, z) = asm_mask(p)?;
        if z {
            return p.err(format!("{m}：本 op 只合并，不清零"));
        }
        p.expect(",")?;
        let a = asm_vreg(p, Some(d.width))?.of(Some(elem));
        p.expect(",")?;
        let sae = p.eat("{");
        if sae {
            if p.word()? != "sae" || d.width != VecWidth::Z {
                return p.err(format!("{m}：只认 512 位的 `{{sae}}`"));
            }
            p.expect("}")?;
            p.expect(",")?;
        }
        let imm = asm_int(p)?;
        p.end_line()?;
        let Ok(imm) = u8::try_from(imm) else { return p.err(format!("{m}：立即数 {imm} 超出 0..256")) };
        let block = p.block();
        Ok(Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), block, d, a, k, imm, sae))
    }
}

impl AsmPrint for MaskRndScaleOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (r, m) = self.raw(ssa)?;
        let (d, dn) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Rm::Reg(an) = r.rm else { unreachable!() };
        let name = |n: u8| Vreg::new(d.width, n).asm_name().unwrap_or_default();
        let sae = if r.b { "{sae}, " } else { "" };
        Ok(format!("{m} {}{}, {}, {sae}{}", name(dn), mask_text(r.aaa, false), name(an), r.imm.unwrap_or(0)))
    }
}

impl<'a> MCParse<'a> for MaskRndScaleOp {
    const MATCH: &'static [(u64, u64)] = &[evex_pattern(M0F3A, P66, Some(false), 0x08, true), evex_pattern(M0F3A, P66, Some(true), 0x09, true)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let (r, n) = decode_exact(p, true, OP)?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.2 == r.w && f.3 == r.opcode) else { return p.err(format!("不是 {OP} 的编码")) };
        let width = if r.b { (r.l == 0).then_some(VecWidth::Z) } else { WIDTHS.get(usize::from(r.l)).copied() };
        let (true, M0F3A, P66, false, Some(width), Rm::Reg(an), 0) = (r.evex, r.map, r.pp, r.z, width, r.rm.clone(), r.vvvv) else {
            return p.err(format!("不是 {OP} 的编码"));
        };
        p.advance(n);
        let block = p.block();
        let (d, a) = (Vreg::new(width, r.reg).of(Some(elem)), Vreg::new(width, an).of(Some(elem)));
        Ok(Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), block, d, a, r.aaa, r.imm.unwrap_or(0), r.b))
    }
}

const WIDTHS: [VecWidth; 3] = [VecWidth::X, VecWidth::Y, VecWidth::Z];

impl MCPrint for MaskRndScaleOp {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.raw(ssa)?.0.emit(out, OP)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc_plain, rejects_asm_plain};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc_plain::<MaskRndScaleOp>(&[
            ("vrndscaleps zmm0 {k1}, zmm1, 9", &[0x62, 0xF3, 0x7D, 0x49, 0x08, 0xC1, 0x09]),
            ("vrndscaleps zmm0 {k1}, zmm1, {sae}, 9", &[0x62, 0xF3, 0x7D, 0x19, 0x08, 0xC1, 0x09]),
            ("vrndscalepd zmm0 {k2}, zmm1, 4", &[0x62, 0xF3, 0xFD, 0x4A, 0x09, 0xC1, 0x04]),
            ("vrndscaleps zmm0, zmm1, 9", &[0x62, 0xF3, 0x7D, 0x48, 0x08, 0xC1, 0x09]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<MaskRndScaleOp>(&["vrndscaleps zmm0 {k1} {z}, zmm1, 9", "vrndscaleps zmm0, zmm1, 256", "vrndscaleps ymm0, ymm1, {sae}, 9"]);
    }
}
