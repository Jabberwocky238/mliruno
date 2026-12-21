//! 上游 MLIR x86 方言的 `x86.avx512.mask.compress`：AVX-512 `vcompressps` / `vpcompressd` …：按掩码把选中的元素连续放到前面。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError, Reg};
use mlircontext::Context;

use super::enc::Rm;
use super::vex::{M0F38, P66, Raw, asm_mask, asm_vreg, decode_exact, evex_pattern, kreg_of, mask_text, vreg_of, vreg_ty};
use super::vreg::{Elem, Kreg, Vreg};


#[mlir::op(
    "x86.avx512.mask.compress",
    generic_when = Self::reg_form,
    format = "$k `,` $a (`,` $src^)? attr-dict `:` type($dst) (`,` type($src)^)?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(a, dst))
)]
#[derive(PartialEq)]
pub struct MaskCompressOp {
    #[dtype(i1 = dst)]
    pub k: ValueId,
    pub a: ValueId,
    pub src: Vec<ValueId>,
    pub constant_src: Option<Attribute<'static>>,
    pub dst: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AVX-512F `EVEX.128/256/512.66.0F38.W0 8A /r`（`vcompressps`）、`.W1 8A`（`vcompresspd`）、`.W0 8B`（`vpcompressd`）、
// `.W1 8B`（`vpcompressq`），Op/En MR：结果在 ModRM.r/m、源 `a` 在 ModRM.reg，掩码 `k` 在 EVEX.aaa。
// 有 `src` 时合并（`src` 与结果同一寄存器），没有时清零 `{z}`；`constant_src` 写不成指令。按结果寄存器的元素类型选指令。

const OP: &str = "x86.avx512.mask.compress";

/// （元素类型，助记符，W，opcode）
const FORMS: [(Elem, &str, bool, u8); 4] = [(Elem::F32, "vcompressps", false, 0x8A), (Elem::F64, "vcompresspd", true, 0x8A), (Elem::I32, "vpcompressd", false, 0x8B), (Elem::I64, "vpcompressq", true, 0x8B)];

impl MaskCompressOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.dst))
    }

    /// 编码字段与助记符
    fn raw(&self, ssa: &SsaCfg<'_>) -> Result<(Raw, &'static str), PrintError> {
        if self.constant_src.is_some() {
            return Err(PrintError::new(format!("{OP}: 常量 passthru（constant_src）写不成指令")));
        }
        let (d, dn) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Some(&(_, m, w, opcode)) = FORMS.iter().find(|f| Some(f.0) == d.elem) else {
            return Err(PrintError::new(format!("{OP}: 结果 {} 没带 f32 / f64 / i32 / i64 元素类型", ssa.interners().legacy_type(self.dst))));
        };
        let (a, an) = vreg_of(ssa, self.a, OP)?;
        if a.width != d.width {
            return Err(PrintError::new(format!("{OP}: 源与结果宽度不同")));
        }
        let k = kreg_of(ssa, self.k, OP)?;
        let z = match self.src.as_slice() {
            [] => true,
            [s] if vreg_of(ssa, *s, OP)?.1 == dn => false,
            _ => return Err(PrintError::new(format!("{OP}: passthru 须与结果同一寄存器"))),
        };
        if z && k == 0 {
            return Err(PrintError::new(format!("{OP}: 清零须带掩码（k1..k7）")));
        }
        Ok((Raw { evex: true, map: M0F38, pp: P66, w, l: d.width as u8, opcode, reg: an, rm: Rm::Reg(dn), aaa: k, z, ..Raw::default() }, m))
    }
}

impl<'a> AsmParse<'a> for MaskCompressOp {
    const MNEMONICS: &'static [&'static str] = &["vcompressps", "vcompresspd", "vpcompressd", "vpcompressq"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.1 == m) else { return p.err("不是 vcompress / vpcompress") };
        let d = asm_vreg(p, None)?.of(Some(elem));
        let (k, z) = asm_mask(p)?;
        p.expect(",")?;
        let a = asm_vreg(p, Some(d.width))?.of(Some(elem));
        p.end_line()?;
        let src = if z { alloc::vec::Vec::new() } else { alloc::vec![p.read_reg(ssa, d.unit(), d.to_type())] };
        let kr = Kreg { num: Some(k) };
        let k = p.read_reg(ssa, kr.unit(), kr.to_type());
        let a = p.read_reg(ssa, a.unit(), a.to_type());
        p.def_reg(Some(d.unit()));
        Ok(Self { k, a, src, dst: ssa.interners().legacy_ty(&d.to_type()), ..Self::default() })
    }
}

impl AsmPrint for MaskCompressOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (r, m) = self.raw(ssa)?;
        let (d, _) = vreg_ty(ssa.interners().legacy_type(self.dst), OP)?;
        let Rm::Reg(dn) = r.rm else { unreachable!() };
        let name = |n: u8| Vreg::new(d.width, n).asm_name().unwrap_or_default();
        Ok(format!("{m} {}{}, {}", name(dn), mask_text(r.aaa, r.z), name(r.reg)))
    }
}

impl<'a> MCParse<'a> for MaskCompressOp {
    const MATCH: &'static [(u64, u64)] = &[evex_pattern(M0F38, P66, None, 0x8A, true), evex_pattern(M0F38, P66, None, 0x8B, true)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let (r, n) = decode_exact(p, false, OP)?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.2 == r.w && f.3 == r.opcode) else { return p.err(format!("不是 {OP} 的编码")) };
        let width = [super::vreg::VecWidth::X, super::vreg::VecWidth::Y, super::vreg::VecWidth::Z].get(usize::from(r.l)).copied();
        let (true, M0F38, P66, false, Some(width), Rm::Reg(dn), 0) = (r.evex, r.map, r.pp, r.b, width, r.rm.clone(), r.vvvv) else {
            return p.err(format!("不是 {OP} 的编码"));
        };
        if r.z && r.aaa == 0 {
            return p.err(format!("{OP}：清零须带掩码"));
        }
        p.advance(n);
        let d = Vreg::new(width, dn).of(Some(elem));
        let a = Vreg::new(width, r.reg).of(Some(elem));
        let src = if r.z { alloc::vec::Vec::new() } else { alloc::vec![p.read_reg(ssa, d.unit(), d.to_type())] };
        let kr = Kreg { num: Some(r.aaa) };
        let k = p.read_reg(ssa, kr.unit(), kr.to_type());
        let a = p.read_reg(ssa, a.unit(), a.to_type());
        p.def_reg(Some(d.unit()));
        Ok(Self { k, a, src, dst: ssa.interners().legacy_ty(&d.to_type()), ..Self::default() })
    }
}

impl MCPrint for MaskCompressOp {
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
        check_asm_mc_plain::<MaskCompressOp>(&[
            ("vcompressps zmm0 {k1}, zmm1", &[0x62, 0xF2, 0x7D, 0x49, 0x8A, 0xC8]),
            ("vcompressps zmm0 {k1} {z}, zmm1", &[0x62, 0xF2, 0x7D, 0xC9, 0x8A, 0xC8]),
            ("vcompresspd zmm2 {k3}, zmm17", &[0x62, 0xE2, 0xFD, 0x4B, 0x8A, 0xCA]),
            ("vpcompressd zmm0 {k1}, zmm1", &[0x62, 0xF2, 0x7D, 0x49, 0x8B, 0xC8]),
            ("vpcompressq zmm0 {k1} {z}, zmm1", &[0x62, 0xF2, 0xFD, 0xC9, 0x8B, 0xC8]),
            ("vcompressps ymm0 {k1}, ymm1", &[0x62, 0xF2, 0x7D, 0x29, 0x8A, 0xC8]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<MaskCompressOp>(&["vcompressps zmm0 {z}, zmm1", "vcompressps zmm0 {k1}, ymm1", "vcompressps zmm0 {k0}, zmm1"]);
    }
}
