//! 上游 MLIR x86 方言的 `x86.avx512.vp2intersect`：AVX512-VP2INTERSECT `vp2intersectd` / `vp2intersectq`：两组掩码，标出在对方里出现过的元素。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, ValueId};

use alloc::format;
use alloc::string::String;

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, PrintError, Reg};
use mlircontext::Context;

use super::enc::Rm;
use super::vex::{M0F38, PF2, Raw, asm_vreg, decode_exact, evex_pattern, vreg_of};
use super::vreg::{Elem, Kreg, VecWidth, Vreg};


#[mlir::op(
    "x86.avx512.vp2intersect",
    generic_when = Self::reg_form,
    format = "$a `,` $b attr-dict `:` type($a)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, X86IntrinsicOp, AllTypesMatch(a, b))
)]
#[derive(PartialEq)]
pub struct Vp2IntersectOp {
    pub a: ValueId,
    pub b: ValueId,
    #[dtype(i1 = a)]
    pub k1: Ty,
    #[dtype(i1 = a)]
    pub k2: Ty,
}

// ---- 汇编 / 机器码：寄存器分配后的身份 ----
//
// AVX512-VP2INTERSECT `EVEX.128/256/512.F2.0F38.W0 68 /r`（`vp2intersectd`）/ `.W1`（`vp2intersectq`），RVM：
// 结果是一对掩码寄存器 k(2n)、k(2n+1)（汇编只写前一个，在 ModRM.reg），`a` 在 vvvv、`b` 在 r/m。按源的元素类型选指令。

const OP: &str = "x86.avx512.vp2intersect";

/// （元素类型，助记符，W）
const FORMS: [(Elem, &str, bool); 2] = [(Elem::I32, "vp2intersectd", false), (Elem::I64, "vp2intersectq", true)];

const WIDTHS: [VecWidth; 3] = [VecWidth::X, VecWidth::Y, VecWidth::Z];

impl Vp2IntersectOp {
    /// 寄存器形式（分配寄存器之后）：IR 一律写通用格式
    fn reg_form(&self, ssa: &SsaCfg<'_>) -> bool {
        super::vreg::is_reg(ssa.interners().legacy_type(self.k1))
    }

    fn raw(&self, ssa: &SsaCfg<'_>) -> Result<(Raw, &'static str, VecWidth), PrintError> {
        let ((a, an), (b, bn)) = (vreg_of(ssa, self.a, OP)?, vreg_of(ssa, self.b, OP)?);
        let Some(&(_, m, w)) = FORMS.iter().find(|f| Some(f.0) == a.elem) else {
            return Err(PrintError::new(format!("{OP}: 源 {} 没带 i32 / i64 元素类型", ssa.value(self.a).ty())));
        };
        if a.width != b.width {
            return Err(PrintError::new(format!("{OP}: 两个源宽度不同")));
        }
        let (k1, k2) = (Kreg::from_type(ssa.interners().legacy_type(self.k1)).ok().and_then(|k| k.num), Kreg::from_type(ssa.interners().legacy_type(self.k2)).ok().and_then(|k| k.num));
        let k = match (k1, k2) {
            (Some(k), Some(k2)) if k % 2 == 0 && k2 == k + 1 => k,
            _ => return Err(PrintError::new(format!("{OP}: 结果须是一对已分配的掩码寄存器 k(2n)、k(2n+1)"))),
        };
        Ok((Raw { evex: true, map: M0F38, pp: PF2, w, l: a.width as u8, opcode: 0x68, reg: k, vvvv: an, rm: Rm::Reg(bn), ..Raw::default() }, m, a.width))
    }

    /// 读到的物理编号建成 op：两个源读寄存器，结果写 k(2n)、k(2n+1)
    fn build<'a>(ssa: &mut SsaCfg<'a>, read: &mut impl FnMut(&mut SsaCfg<'a>, u32, mlircontext::Type<'a>) -> ValueId, def: &mut impl FnMut(Option<u32>), a: Vreg, b: Vreg, k: u8) -> Self {
        let a = read(ssa, a.unit(), a.to_type());
        let b = read(ssa, b.unit(), b.to_type());
        let (k1, k2) = (Kreg { num: Some(k) }, Kreg { num: Some(k + 1) });
        def(Some(k1.unit()));
        def(Some(k2.unit()));
        Self { a, b, k1: ssa.interners().legacy_ty(&k1.to_type()), k2: ssa.interners().legacy_ty(&k2.to_type()), ..Self::default() }
    }
}

impl<'a> AsmParse<'a> for Vp2IntersectOp {
    const MNEMONICS: &'static [&'static str] = &["vp2intersectd", "vp2intersectq"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let m = p.word()?;
        let Some(&(elem, ..)) = FORMS.iter().find(|f| f.1 == m) else { return p.err("不是 vp2intersectd / vp2intersectq") };
        let w = p.word()?;
        let k = match Kreg::from_asm(w) {
            Some(Kreg { num: Some(k) }) if k % 2 == 0 => k,
            _ => return p.err(format!("{m}：结果须是偶数号掩码寄存器，读到 `{w}`")),
        };
        p.expect(",")?;
        let a = asm_vreg(p, None)?.of(Some(elem));
        p.expect(",")?;
        let b = asm_vreg(p, Some(a.width))?.of(Some(elem));
        p.end_line()?;
        let units = alloc::rc::Rc::new(core::cell::RefCell::new(alloc::vec::Vec::new()));
        let u2 = units.clone();
        let op = Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), &mut |u| u2.borrow_mut().push(u), a, b, k);
        for u in units.borrow().iter() {
            p.def_reg(*u);
        }
        Ok(op)
    }
}

impl AsmPrint for Vp2IntersectOp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        let (r, m, width) = self.raw(ssa)?;
        let Rm::Reg(bn) = r.rm else { unreachable!() };
        let name = |n: u8| Vreg::new(width, n).asm_name().unwrap_or_default();
        Ok(format!("{m} k{}, {}, {}", r.reg, name(r.vvvv), name(bn)))
    }
}

impl<'a> MCParse<'a> for Vp2IntersectOp {
    const MATCH: &'static [(u64, u64)] = &[evex_pattern(M0F38, PF2, None, 0x68, true)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let (r, n) = decode_exact(p, false, OP)?;
        let elem = if r.w { Elem::I64 } else { Elem::I32 };
        let (true, M0F38, PF2, 0x68, false, false, 0, Some(width), Rm::Reg(bn)) = (r.evex, r.map, r.pp, r.opcode, r.z, r.b, r.aaa, WIDTHS.get(usize::from(r.l)).copied(), r.rm.clone()) else {
            return p.err(format!("不是 {OP} 的编码"));
        };
        // 结果寄存器只编偶数号（ModRM.reg 的最低位、高位都不用）
        if r.reg & 1 != 0 || r.reg >= 8 {
            return p.err(format!("{OP}：结果寄存器字段不对"));
        }
        p.advance(n);
        let v = |n: u8| Vreg::new(width, n).of(Some(elem));
        let units = alloc::rc::Rc::new(core::cell::RefCell::new(alloc::vec::Vec::new()));
        let u2 = units.clone();
        let op = Self::build(ssa, &mut |s, u, t| p.read_reg(s, u, t), &mut |u| u2.borrow_mut().push(u), v(r.vvvv), v(bn), r.reg);
        for u in units.borrow().iter() {
            p.def_reg(*u);
        }
        Ok(op)
    }
}

impl MCPrint for Vp2IntersectOp {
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
        check_asm_mc_plain::<Vp2IntersectOp>(&[
            ("vp2intersectd k0, zmm1, zmm2", &[0x62, 0xF2, 0x77, 0x48, 0x68, 0xC2]),
            ("vp2intersectq k2, zmm1, zmm2", &[0x62, 0xF2, 0xF7, 0x48, 0x68, 0xD2]),
            ("vp2intersectd k6, ymm1, ymm2", &[0x62, 0xF2, 0x77, 0x28, 0x68, 0xF2]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm_plain::<Vp2IntersectOp>(&["vp2intersectd k1, zmm1, zmm2", "vp2intersectd k0, zmm1, ymm2"]);
    }
}
