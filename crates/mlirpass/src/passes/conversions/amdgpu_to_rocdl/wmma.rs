//! 点积与 WMMA：`amdgpu.dot` → `rocdl.*dot*`，`amdgpu.wmma` → `rocdl.wmma.*`（RDNA3 / RDNA4）

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{amdgpu, llvm, rocdl};

use super::{I32, bitcast, int, make};
use crate::passes::conversions::{Cast, LlvmTypes};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(Dot(types, chipset)).add(Wmma(types, chipset));
}

fn is(t: Ty, k: FloatKind) -> bool {
    matches!(t, TypeData::Float(x) if *x == k)
}

/// 布尔属性：真为 `true`，假不写（缺省就是假）
fn flag(b: bool) -> Option<Attr> {
    b.then_some(AttrData::Bool(true))
}

fn dot1(c: Chipset) -> bool {
    match c.major {
        9 => c >= Chipset::new(9, 0, 6),
        10 if c.minor == 1 => c.stepping == 1 || c.stepping == 2,
        10 => c.minor >= 3,
        _ => false,
    }
}

fn dot7(c: Chipset) -> bool {
    c.major >= 11 || dot1(c)
}

fn dot8(c: Chipset) -> bool {
    c.major >= 11
}

fn rdna4(c: Chipset) -> bool {
    c.major == 12 && c.minor == 0
}

fn dot9(c: Chipset) -> bool {
    c.major == 11 || rdna4(c)
}

fn dot10(c: Chipset) -> bool {
    c.major == 11 || rdna4(c) || (c.major != 12 && dot1(c))
}

fn dot11(c: Chipset) -> bool {
    (c.major == 11 && c.minor == 7) || rdna4(c)
}

fn dot12(c: Chipset) -> bool {
    c == Chipset::new(9, 5, 0) || c.major == 11 || rdna4(c)
}

/// 打包向量操作数（MLIR `convertPackedVectorOperand`）：≤ 8 位整数转成 i32（多个字时 i32 向量）
fn pack_vector(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId) -> ValueId {
    let t = rw.ty_of(v);
    let n = t.element_count().unwrap_or(0) as i64;
    if let TypeData::Integer { width, .. } = *t.element_type()
        && width <= 8
    {
        let words = (n * i64::from(width) + 31) / 32;
        let to = if words > 1 { Type::vector(&[words], &[], I32) } else { I32 };
        return bitcast(rw, op, v, to);
    }
    v
}

/// `amdgpu.dot` → `rocdl.{f,s,u,su}dot*` / `dot4.f32.*`（MLIR `dotOpToIntrinsic`）
struct Dot(LlvmTypes, Chipset);

impl<'a> Rule<'a> for Dot {
    type Root = amdgpu::DotOp;

    fn rewrite(&self, r: &amdgpu::DotOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (t, c) = (&self.0, self.1);
        let ae = rw.ty_of(r.source_a).element_type().clone();
        let be = rw.ty_of(r.source_b).element_type().clone();
        let dest = rw.ty_of(r.dest_c);
        let (ua, ub) = (r.unsigned_a, r.unsigned_b);
        let a = Cast::operand(rw, t, r.source_a, op);
        let a = pack_vector(rw, op, a);
        let b = Cast::operand(rw, t, r.source_b, op);
        let b = pack_vector(rw, op, b);
        let cv = Cast::operand(rw, t, r.dest_c, op);
        let res = t.convert(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let clamp = flag(r.clamp);
        let v = if is(&ae, FloatKind::F16) && is(&be, FloatKind::F16) {
            if is(&dest, FloatKind::F32) && dot10(c) {
                make(rw, op, &rocdl::Fdot2Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
            } else if is(&dest, FloatKind::F16) && dot9(c) {
                make(rw, op, &rocdl::Fdot2F16F16Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
            } else {
                return false;
            }
        } else if is(&ae, FloatKind::BF16) && is(&be, FloatKind::BF16) {
            if is(&dest, FloatKind::F32) && dot12(c) {
                make(rw, op, &rocdl::Fdot2F32Bf16Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
            } else if is(&dest, FloatKind::BF16) && dot9(c) {
                make(rw, op, &rocdl::Fdot2Bf16Bf16Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
            } else {
                return false;
            }
        } else if let (TypeData::Integer { width, .. }, TypeData::Integer { .. }, true) = (&ae, &be, dest.is_int(32)) {
            let w = *width;
            if ua != ub {
                if !dot8(c) {
                    return false;
                }
                let (sign_a, sign_b) = (flag(!ua), flag(!ub));
                match w {
                    8 => make(rw, op, &rocdl::Sudot4Op { sign_a, a, sign_b, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    4 => make(rw, op, &rocdl::Sudot8Op { sign_a, a, sign_b, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    _ => return false,
                }
            } else {
                let ok = match w {
                    16 => dot1(c),
                    8 | 4 if ua => dot7(c),
                    8 | 4 => dot1(c) || dot8(c),
                    _ => false,
                };
                if !ok {
                    return false;
                }
                match (w, ua) {
                    (16, true) => make(rw, op, &rocdl::Udot2Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    (16, false) => make(rw, op, &rocdl::Sdot2Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    (8, true) => make(rw, op, &rocdl::Udot4Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    (8, false) => make(rw, op, &rocdl::Sdot4Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    (_, true) => make(rw, op, &rocdl::Udot8Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                    (_, false) => make(rw, op, &rocdl::Sdot8Op { a, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                }
            }
        } else {
            let f8 = |e: Ty| if is(e, FloatKind::F8E4M3FN) { Some(true) } else if is(e, FloatKind::F8E5M2) { Some(false) } else { None };
            let (Some(fa), Some(fb)) = (f8(&ae), f8(&be)) else { return false };
            if !is(&dest, FloatKind::F32) || !dot11(c) {
                return false;
            }
            match (fa, fb) {
                (true, true) => make(rw, op, &rocdl::Dot4F32Fp8Fp8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                (true, false) => make(rw, op, &rocdl::Dot4F32Fp8Bf8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                (false, true) => make(rw, op, &rocdl::Dot4F32Bf8Fp8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
                (false, false) => make(rw, op, &rocdl::Dot4F32Bf8Bf8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            }
        };
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// WMMA 输入操作数（MLIR `wmmaPushInputOperand`）：≤ 8 位的元素打包成整数 / i32 向量，
/// 原类型是整数时另给出 sign 标志
fn wmma_input(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, orig: Ty, unsigned: bool) -> (ValueId, Option<bool>) {
    let t = rw.ty_of(v);
    let e = t.element_type().clone();
    let Some(w) = e.bit_width().filter(|&w| w <= 8) else { return (v, None) };
    let sign = match orig.element_type() {
        TypeData::Integer { signedness, .. } => Some(match signedness {
            mlircontext::Signedness::Unsigned => false,
            mlircontext::Signedness::Signed => true,
            mlircontext::Signedness::Signless => !unsigned,
        }),
        _ => None,
    };
    let bits = t.element_count().unwrap_or(0) as u32 * w;
    let to = if bits <= 32 { int(bits) } else { Type::vector(&[i64::from(bits / 32)], &[], I32) };
    let mut x = if *rw.ty_of(v) == to { v } else { bitcast(rw, op, v, to) };
    if bits < 32 {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        x = make(rw, op, &llvm::ZExtOp { arg: x, res: h_res, ..Default::default() });
    }
    (x, sign)
}

/// bf16 向量换成同长 i16 向量（WMMA 在 gfx1250 之前用 i16 表示 bf16）
fn bf16_to_i16(t: Ty) -> Option<Ty> {
    is(t.element_type(), FloatKind::BF16).then(|| Type::vector(&[t.element_count().unwrap_or(0) as i64], &[], int(16)))
}

/// `amdgpu.wmma` → `rocdl.wmma.*`（RDNA3 / RDNA4，MLIR `wmmaOpToIntrinsicRDNA`）
struct Wmma(LlvmTypes, Chipset);

impl<'a> Rule<'a> for Wmma {
    type Root = amdgpu::WMMAOp;

    fn rewrite(&self, r: &amdgpu::WMMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (t, c) = (&self.0, self.1);
        let rdna3 = c.major == 11;
        if !rdna3 && !rdna4(c) {
            return false;
        }
        let (ao, bo, co) = (rw.ty_of(r.source_a), rw.ty_of(r.source_b), rw.ty_of(r.dest_c));
        let (ae, be, de) = (ao.element_type().clone(), bo.element_type().clone(), co.element_type().clone());
        let k = r.k.as_i64().unwrap_or(0);
        let subword = r.subword_offset.as_ref().map_or(0, |a| a.as_i64().unwrap_or(0));
        if c.major >= 12 && subword != 0 {
            return false;
        }
        let f8 = |e: Ty| if is(e, FloatKind::F8E4M3FN) { Some(true) } else if is(e, FloatKind::F8E5M2) { Some(false) } else { None };
        #[derive(Clone, Copy)]
        enum W {
            F32F16,
            F32Bf16,
            F16F16,
            Bf16Bf16,
            Iu8,
            Iu4,
            Iu4K32,
            F8(bool, bool),
        }
        let w = if k == 16 {
            if is(&ae, FloatKind::F16) && is(&de, FloatKind::F32) {
                W::F32F16
            } else if is(&ae, FloatKind::BF16) && is(&de, FloatKind::F32) {
                W::F32Bf16
            } else if is(&ae, FloatKind::F16) && is(&de, FloatKind::F16) {
                W::F16F16
            } else if is(&ae, FloatKind::BF16) && is(&de, FloatKind::BF16) {
                W::Bf16Bf16
            } else if ae.is_int(8) && de.is_int(32) {
                W::Iu8
            } else if ae.is_int(4) && de.is_int(32) {
                W::Iu4
            } else if let (false, Some(fa), Some(fb), true) = (rdna3, f8(&ae), f8(&be), is(&de, FloatKind::F32)) {
                W::F8(fa, fb)
            } else {
                return false;
            }
        } else if k == 32 && !rdna3 && ae.is_int(4) && de.is_int(32) {
            W::Iu4K32
        } else {
            return false;
        };

        let out = t.convert(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let raw_out = bf16_to_i16(&out).unwrap_or_else(|| out.clone());
        let mut a = Cast::operand(rw, t, r.source_a, op);
        if let Some(i) = bf16_to_i16(rw.ty_of(a)) {
            a = bitcast(rw, op, a, i);
        }
        let mut b = Cast::operand(rw, t, r.source_b, op);
        if let Some(i) = bf16_to_i16(rw.ty_of(b)) {
            b = bitcast(rw, op, b, i);
        }
        let mut cv = Cast::operand(rw, t, r.dest_c, op);
        if let Some(i) = bf16_to_i16(rw.ty_of(cv)) {
            cv = bitcast(rw, op, cv, i);
        }
        let (a, sa) = wmma_input(rw, op, a, &ao, r.unsigned_a);
        let (b, sb) = wmma_input(rw, op, b, &bo, r.unsigned_b);
        let (sign_a, sign_b) = (sa.and_then(flag), sb.and_then(flag));
        let opsel = flag(subword != 0);
        let clamp = flag(r.clamp);
        let res = raw_out.clone();
        let v = match w {
            W::F32F16 => make(rw, op, &rocdl::WmmaF3216x16x16F16Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F32Bf16 => make(rw, op, &rocdl::WmmaF3216x16x16Bf16Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F16F16 => make(rw, op, &rocdl::WmmaF1616x16x16F16Op { a, b, c: cv, opsel, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::Bf16Bf16 => make(rw, op, &rocdl::WmmaBf1616x16x16Bf16Op { a, b, c: cv, opsel, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::Iu8 => make(rw, op, &rocdl::WmmaI3216x16x16Iu8Op { sign_a, a, sign_b, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::Iu4 => make(rw, op, &rocdl::WmmaI3216x16x16Iu4Op { sign_a, a, sign_b, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::Iu4K32 => make(rw, op, &rocdl::WmmaI3216x16x32Iu4Op { sign_a, a, sign_b, b, c: cv, clamp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F8(true, true) => make(rw, op, &rocdl::WmmaF3216x16x16Fp8Fp8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F8(true, false) => make(rw, op, &rocdl::WmmaF3216x16x16Fp8Bf8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F8(false, false) => make(rw, op, &rocdl::WmmaF3216x16x16Bf8Bf8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            W::F8(false, true) => make(rw, op, &rocdl::WmmaF3216x16x16Bf8Fp8Op { a, b, c: cv, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        };
        let v = if raw_out != out { bitcast(rw, op, v, out) } else { v };
        Cast::replace(rw, op, &[v]);
        true
    }
}
