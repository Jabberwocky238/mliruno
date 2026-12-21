//! 上游 MLIR x86 方言的 `x86.avx512.mask.scalef`：AVX-512 `vscalefps` / `vscalefpd`（带写掩码）。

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
use super::vex::{M0F38, P66, Raw, asm_mask, asm_vreg, decode_exact, evex_pattern, kreg_of, mask_text, vreg_of, vreg_ty};
use super::vreg::{Elem, Kreg, VecWidth, Vreg};


use super::lane_bits;

#[mlir::op(
    "x86.avx512.mask.scalef",
    generic_when = Self::reg_form,
    format = "$src `,` $a `,` $b `,` $k `,` $rounding attr-dict `:` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(src, a, b, dst))
)]
#[derive(PartialEq)]
pub struct MaskScaleFOp {
    pub src: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    #[dtype(map(dst, lane_bits))]
    pub k: ValueId,
    #[dtype(is = i32)]
    pub rounding: ValueId,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AVX-512F `EVEX.512.66.0F38.W0 2C /r`（`vscalefps`）/ `.W1`（`vscalefpd`），RVM，掩码合并：`src` 与结果同一寄存器，
// `a` 在 vvvv、`b` 在 r/m、`k` 在 EVEX.aaa（k0 即不带掩码）。`rounding` 须是常量：4 为当前方式；8..11 为嵌入舍入
// `{rn-sae}` / `{rd-sae}` / `{ru-sae}` / `{rz-sae}`（EVEX.b，舍入方式在 L'L，只有 512 位）。按结果的元素类型选指令。

const OP: &str = "x86.avx512.mask.scalef";

/// （元素类型，助记符，W）
const FORMS: [(Elem, &str, bool); 2] = [(Elem::F32, "vscalefps", false), (Elem::F64, "vscalefpd", true)];

/// 嵌入舍入的写法，下标为 `rounding - 8`（即 L'L）
const ROUNDING: [&str; 4] = ["rn-sae", "rd-sae", "ru-sae", "rz-sae"];
const CUR_DIRECTION: i64 = 4;

const WIDTHS: [VecWidth; 3] = [VecWidth::X, VecWidth::Y, VecWidth::Z];

impl MaskScaleFOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    fn raw(&self, ssa: &SsaCfg<'_>) -> Result<(Raw, &'static str), PrintError> {
        let (d, dn) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Some(&(_, m, w)) = FORMS.iter().find(|f| Some(f.0) == d.elem) else {
            return Err(PrintError::new(format!("{OP}: 结果 {} 没带 f32 / f64 元素类型", ssa.interners().legacy_type(self.dst))));
        };
        if vreg_of(ssa, self.src, OP)?.1 != dn {
            return Err(PrintError::new(format!("{OP}: src 须与结果同一寄存器（合并）")));
        }
        let ((a, an), (b, bn)) = (vreg_of(ssa, self.a, OP)?, vreg_of(ssa, self.b, OP)?);
        if a.width != d.width || b.width != d.width {
            return Err(PrintError::new(format!("{OP}: 源与结果宽度不同")));
        }
        let rc = match ssa.const_int(self.rounding).and_then(ApInt::as_i64) {
            Some(CUR_DIRECTION) => None,
            Some(r @ 8..=11) if d.width == VecWidth::Z => Some((r - 8) as u8),
            _ => return Err(PrintError::new(format!("{OP}: rounding 须是常量 4，或 512 位时的 8..11（嵌入舍入）"))),
        };
        let k = kreg_of(ssa, self.k, OP)?;
        let l = rc.unwrap_or(d.width as u8);
        Ok((Raw { evex: true, map: M0F38, pp: P66, w, l, opcode: 0x2C, reg: dn, vvvv: an, rm: Rm::Reg(bn), aaa: k, b: rc.is_some(), ..Raw::default() }, m))
    }

    /// 读到的物理编号建成 op：`src`、`a`、`b`、`k` 读寄存器，`rounding` 建立即数伪 op
    fn build<'a>(ssa: &mut SsaCfg<'a>, read: &mut impl FnMut(&mut SsaCfg<'a>, u32, mlircontext::Type<'a>) -> ValueId, block: mlircontext::BlockId, d: Vreg, a: Vreg, b: Vreg, k: u8, rc: Option<u8>) -> Self {
        let src = read(ssa, d.unit(), d.to_type());
        let a = read(ssa, a.unit(), a.to_type());
        let b = read(ssa, b.unit(), b.to_type());
        let kr = Kreg { num: Some(k) };
        let k = read(ssa, kr.unit(), kr.to_type());
        let rounding = make_i32(ssa, block, rc.map_or(CUR_DIRECTION, |r| 8 + i64::from(r)));
        Self { src, a, b, k, rounding, dst: ssa.interners().legacy_ty(&d.to_type()), ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for MaskScaleFOp {
    const MNEMONICS: &'static [&'static str] = &["vscalefps", "vscalefpd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.1 == m) else { return p.err("不是 vscalefps / vscalefpd") };
        let d = asm_vreg(p, None)?.of(Some(elem));
        let (k, z) = asm_mask(p)?;
        if z {
            return p.err(format!("{m}：本 op 只合并，不清零"));
        }
        p.expect(",")?;
        let a = asm_vreg(p, Some(d.width))?.of(Some(elem));
        p.expect(",")?;
        let b = asm_vreg(p, Some(d.width))?.of(Some(elem));
        let mut rc = None;
        if p.eat(",") {
            p.expect("{")?;
            // `rn-sae`：读到 `-` 为止的两段
            let w = p.word()?;
            p.expect("-")?;
            let sae = p.word()?;
            let Some(i) = ROUNDING.iter().position(|r| r.split_once('-') == Some((w, sae))) else { return p.err(format!("{m}：舍入 `{w}-{sae}` 不对")) };
            p.expect("}")?;
            if d.width != VecWidth::Z {
                return p.err(format!("{m}：嵌入舍入只有 512 位"));
            }
            rc = Some(i as u8);
        }
        p.end_line()?;
        let block = p.block();
        Ok(Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), block, d, a, b, k, rc))
    }
}

impl AsmPrint for MaskScaleFOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (r, m) = self.raw(ssa)?;
        let (d, dn) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Rm::Reg(bn) = r.rm else { unreachable!() };
        let name = |n: u8| Vreg::new(d.width, n).asm_name().unwrap_or_default();
        let rc = if r.b { format!(", {{{}}}", ROUNDING[usize::from(r.l & 3)]) } else { String::new() };
        Ok(format!("{m} {}{}, {}, {}{rc}", name(dn), mask_text(r.aaa, false), name(r.vvvv), name(bn)))
    }
}

impl<'a> MCParse<'a> for MaskScaleFOp {
    const MATCH: &'static [(u64, u64)] = &[evex_pattern(M0F38, P66, None, 0x2C, true)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let (r, n) = decode_exact(p, false, OP)?;
        let elem = if r.w { Elem::F64 } else { Elem::F32 };
        let (width, rc) = if r.b { (Some(VecWidth::Z), Some(r.l)) } else { (WIDTHS.get(usize::from(r.l)).copied(), None) };
        let (true, M0F38, P66, 0x2C, false, Some(width), Rm::Reg(bn)) = (r.evex, r.map, r.pp, r.opcode, r.z, width, r.rm.clone()) else {
            return p.err(format!("不是 {OP} 的编码"));
        };
        p.advance(n);
        let block = p.block();
        let v = |n: u8| Vreg::new(width, n).of(Some(elem));
        Ok(Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), block, v(r.reg), v(r.vvvv), v(bn), r.aaa, rc))
    }
}

impl MCPrint for MaskScaleFOp {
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
        check_asm_mc_plain::<MaskScaleFOp>(&[
            ("vscalefps zmm0 {k1}, zmm1, zmm2", &[0x62, 0xF2, 0x75, 0x49, 0x2C, 0xC2]),
            ("vscalefps zmm0 {k1}, zmm1, zmm2, {rn-sae}", &[0x62, 0xF2, 0x75, 0x19, 0x2C, 0xC2]),
            ("vscalefpd zmm0 {k1}, zmm1, zmm2, {rz-sae}", &[0x62, 0xF2, 0xF5, 0x79, 0x2C, 0xC2]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<MaskScaleFOp>(&["vscalefps zmm0 {k1} {z}, zmm1, zmm2", "vscalefps ymm0, ymm1, ymm2, {rn-sae}", "vscalefps zmm0, zmm1, zmm2, {rx-sae}"]);
    }
}
