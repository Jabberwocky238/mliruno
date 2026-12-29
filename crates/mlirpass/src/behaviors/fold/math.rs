//! math 方言的折叠与常量物化（MLIR `MathOps.cpp`）。
//!
//! 超越函数只对 f32 / f64 折叠，用纯 Rust 的 `libm` crate 算，不碰主机的 C 库：各家 libm 末位不同（glibc 2.39 的
//! `expm1f(1)` 比正确舍入的值小一个末位），同一份 IR 在不同机器上会折出不同的常量。f32 在 f64 里算好再舍入一次。
//! 取整、绝对值、`copysign` 对所有能表示的格式精确地算。

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, Context};
use mlirformat::{ApFloat, ApInt, Const, Scalar, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::math;

use alloc::vec::Vec;

use super::arith::{attr, binary, bool_scalar, filled, konst, min_normal, poisoned, unary};
use super::{Fold,  Folded};

/// f32 / f64 的一元 libm 函数；`skip` 成立的输入不折叠
fn libm1(ctx: &Context, c: &[Option<Attr>], out: Ty, f: impl Fn(f64) -> f64, skip: impl Fn(ApFloat) -> bool) -> Option<Vec<Folded>> {
    unary(ctx, c, out, |s| {
        let x = s.float()?;
        if skip(x) {
            return None;
        }
        Some(Scalar::Float(rounded(x.kind, f(x.to_f64()))?))
    })
}

/// f32 / f64 的二元 libm 函数
fn libm2(ctx: &Context, c: &[Option<Attr>], out: Ty, f: impl Fn(f64, f64) -> f64) -> Option<Vec<Folded>> {
    binary(ctx, c, out, |a, b| {
        let (x, y) = (a.float()?, b.float()?);
        Some(Scalar::Float(rounded(x.kind, f(x.to_f64(), y.to_f64()))?))
    })
}

/// f64 里算出的结果放回 f32 / f64；别的格式不折
fn rounded(kind: FloatKind, x: f64) -> Option<ApFloat> {
    match kind {
        FloatKind::F64 => ApFloat::from_f64(kind, x),
        FloatKind::F32 => Some(from_f32(x as f32)),
        _ => None,
    }
}

/// f32 原样（保留 NaN 的位）
fn from_f32(x: f32) -> ApFloat {
    ApFloat {
        kind: FloatKind::F32,
        bits: u64::from(x.to_bits())}
}

/// 负数（含 -0）：log / sqrt 一类不折
fn negative(x: ApFloat) -> bool {
    x.is_negative()
}

fn never(_: ApFloat) -> bool {
    false
}

/// 精确的浮点运算（取整等）：在 f64 里算再放回原格式；NaN 变成 quiet NaN
fn exact(ctx: &Context, c: &[Option<Attr>], out: Ty, f: fn(f64) -> f64) -> Option<Vec<Folded>> {
    unary(ctx, c, out, |s| {
        let x = s.float()?;
        Some(Scalar::Float(if x.is_nan() { x.quieted() } else { ApFloat::from_f64(x.kind, f(x.to_f64()))? }))
    })
}

impl<'a> Fold<'a> for math::AcosOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::acos, never)
    }
}

impl<'a> Fold<'a> for math::AcoshOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::acosh, never)
    }
}

impl<'a> Fold<'a> for math::AsinOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::asin, never)
    }
}

impl<'a> Fold<'a> for math::AsinhOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::asinh, never)
    }
}

impl<'a> Fold<'a> for math::AtanOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::atan, never)
    }
}

impl<'a> Fold<'a> for math::AtanhOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::atanh, never)
    }
}

impl<'a> Fold<'a> for math::CbrtOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::cbrt, never)
    }
}

impl<'a> Fold<'a> for math::CosOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::cos, never)
    }
}

impl<'a> Fold<'a> for math::CoshOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::cosh, never)
    }
}

impl<'a> Fold<'a> for math::SinOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::sin, never)
    }
}

impl<'a> Fold<'a> for math::SinhOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::sinh, never)
    }
}

impl<'a> Fold<'a> for math::ErfOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::erf, never)
    }
}

impl<'a> Fold<'a> for math::ErfcOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::erfc, never)
    }
}

impl<'a> Fold<'a> for math::LogOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::log, negative)
    }
}

impl<'a> Fold<'a> for math::Log2Op {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::log2, negative)
    }
}

impl<'a> Fold<'a> for math::Log10Op {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::log10, negative)
    }
}

impl<'a> Fold<'a> for math::SqrtOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::sqrt, negative)
    }
}

impl<'a> Fold<'a> for math::ExpOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::exp, never)
    }
}

impl<'a> Fold<'a> for math::Exp2Op {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::exp2, never)
    }
}

impl<'a> Fold<'a> for math::ExpM1Op {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::expm1, never)
    }
}

impl<'a> Fold<'a> for math::TanOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::tan, never)
    }
}

impl<'a> Fold<'a> for math::TanhOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::tanh, never)
    }
}

impl<'a> Fold<'a> for math::RoundOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::round, never)
    }
}

impl<'a> Fold<'a> for math::TruncOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::trunc, never)
    }
}

impl<'a> Fold<'a> for math::Log1pOp {
    /// 1 + x 是负数时不折（在 x 的格式里算）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm1(ctx, c, self.result, libm::log1p, |x| match x.kind {
            FloatKind::F32 => (x.to_f64() as f32 + 1.0).is_sign_negative(),
            _ => (x.to_f64() + 1.0).is_sign_negative()})
    }
}

impl<'a> Fold<'a> for math::RsqrtOp {
    /// 1 / sqrt(x)，除法在 x 的格式里做；负数不折
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unary(ctx, c, self.result, |s| {
            let x = s.float().filter(|x| !negative(*x))?;
            let root = rounded(x.kind, libm::sqrt(x.to_f64()))?;
            Some(Scalar::Float(rounded(x.kind, 1.0 / root.to_f64())?))
        })
    }
}

impl<'a> Fold<'a> for math::PowFOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        libm2(ctx, c, self.result, libm::pow)
    }
}

impl<'a> Fold<'a> for math::Atan2Op {
    /// 两边都是 0 时得 NaN（任何格式）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if let (Some(a), Some(b)) = (konst(ctx, c, 0), konst(ctx, c, 1))
            && a.is_splat()
            && b.is_splat()
            && let (Some(x), Some(y)) = (a.values[0].float(), b.values[0].float())
            && x.is_zero()
            && y.is_zero()
        {
            return filled(ctx, Scalar::Float(ApFloat::nan(x.kind)), self.result);
        }
        binary(ctx, c, self.result, |a, b| {
            let (x, y) = (a.float()?, b.float()?);
            if x.is_zero() && y.is_zero() {
                return Some(Scalar::Float(ApFloat::nan(x.kind)));
            }
            Some(Scalar::Float(rounded(x.kind, libm::atan2(x.to_f64(), y.to_f64()))?))
        })
    }
}

impl<'a> Fold<'a> for math::SincosOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let mut sin = libm1(ctx, c, self.sin, libm::sin, never)?;
        let cos = libm1(ctx, c, self.cos, libm::cos, never)?;
        sin.extend(cos);
        Some(sin)
    }
}

impl<'a> Fold<'a> for math::AbsF {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unary(ctx, c, self.result, |s| {
            let x = s.float()?;
            Some(Scalar::Float(if x.is_negative() { x.neg() } else { x }))
        })
    }
}

impl<'a> Fold<'a> for math::CopySignOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        binary(ctx, c, self.result, |a, b| {
            let (x, y) = (a.float()?, b.float()?);
            Some(Scalar::Float(if x.is_negative() != y.is_negative() { x.neg() } else { x }))
        })
    }
}

impl<'a> Fold<'a> for math::CeilOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        exact(ctx, c, self.result, f64::ceil)
    }
}

impl<'a> Fold<'a> for math::FloorOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        exact(ctx, c, self.result, f64::floor)
    }
}

impl<'a> Fold<'a> for math::RoundEvenOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        exact(ctx, c, self.result, f64::round_ties_even)
    }
}

impl<'a> Fold<'a> for math::AbsIOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unary(ctx, c, self.result, |s| {
            let x = s.int()?;
            Some(Scalar::Int(if x.is_negative() { x.neg() } else { x }))
        })
    }
}

/// 位计数：结果与操作数同位宽
fn count(ctx: &Context, c: &[Option<Attr>], out: Ty, f: fn(ApInt) -> u32) -> Option<Vec<Folded>> {
    let w = Shaped::int_width_of(ctx.elem(out), ctx).map(|w| w.0)?;
    unary(ctx, c, out, |s| Some(Scalar::Int(ApInt::new(w, i128::from(f(s.int()?))))))
}

impl<'a> Fold<'a> for math::CountLeadingZerosOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        count(ctx, c, self.result, ApInt::count_leading_zeros)
    }
}

impl<'a> Fold<'a> for math::CountTrailingZerosOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        count(ctx, c, self.result, ApInt::count_trailing_zeros)
    }
}

impl<'a> Fold<'a> for math::CtPopOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        count(ctx, c, self.result, ApInt::popcount)
    }
}

/// 整数乘方（按位宽回绕）；i1 与 0 的负数次方不折
fn ipow(base: ApInt, power: ApInt, w: u32) -> Option<ApInt> {
    if w == 1 {
        return None;
    }
    let one = ApInt::new(w, 1);
    if power.is_zero() {
        return Some(one);
    }
    if power.is_negative() {
        if base.is_zero() {
            return None;
        }
        if base.is_one() {
            return Some(one);
        }
        // |base| > 1 → 0；base = -1 → 奇次方 -1、偶次方 1
        if !base.is_all_ones() {
            return Some(ApInt::zero(w));
        }
        return Some(if power.bits() & 1 == 1 { base } else { one });
    }
    let (mut result, mut b, mut p) = (one, base, power);
    loop {
        if p.bits() & 1 == 1 {
            result = result.mul(b);
        }
        p = p.lshr(1);
        if p.is_zero() {
            return Some(result);
        }
        b = b.mul(b);
    }
}

impl<'a> Fold<'a> for math::IPowIOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.result), ctx).map(|w| w.0)?;
        binary(ctx, c, self.result, |a, b| Some(Scalar::Int(ipow(a.int()?, b.int()?, w)?)))
    }
}

impl<'a> Fold<'a> for math::FPowIOp {
    /// 指数能精确地表示成底数的格式时，用 pow 算（只 f32 / f64）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if let Some(p) = poisoned(ctx, c, 2) {
            return Some(p);
        }
        let (a, b) = (konst(ctx, c, 0)?, konst(ctx, c, 1)?);
        if a.elements != b.elements {
            return None;
        }
        let f = |x: Scalar, n: Scalar| -> Option<Scalar> {
            let (x, n) = (x.float()?, n.int()?.signed());
            let e = n as f64;
            if e as i128 != n || ApFloat::from_f64(x.kind, e)?.to_f64() != e {
                return None;
            }
            Some(Scalar::Float(rounded(x.kind, libm::pow(x.to_f64(), e))?))
        };
        let values = if a.is_splat() && b.is_splat() {
            alloc::vec![f(a.values[0], b.values[0])?]
        } else {
            (0..ctx.element_count(a.ty)?).map(|i| f(a.at(i), b.at(i))).collect::<Option<Vec<_>>>()?
        };
        attr(ctx, Const {
            ty: self.result.clone(),
            values,
            elements: a.elements})
    }
}

/// is_finite 一类：标量或 splat 的浮点常量判一个性质
fn classify(ctx: &Context, c: &[Option<Attr>], out: Ty, f: impl Fn(ApFloat) -> Option<bool>) -> Option<Vec<Folded>> {
    let k = konst(ctx, c, 0)?;
    if k.elements && !k.is_splat() {
        return None;
    }
    filled(ctx, bool_scalar(f(k.values.first()?.float()?)?), out)
}

impl<'a> Fold<'a> for math::IsFiniteOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        classify(ctx, c, self.result, |x| Some(!x.is_nan() && !x.is_inf()))
    }
}

impl<'a> Fold<'a> for math::IsInfOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        classify(ctx, c, self.result, |x| Some(x.is_inf()))
    }
}

impl<'a> Fold<'a> for math::IsNaNOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        classify(ctx, c, self.result, |x| Some(x.is_nan()))
    }
}

impl<'a> Fold<'a> for math::IsNormalOp {
    /// 有限、非零、不是非规格数（格式不在 `min_normal` 的表里不折）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        classify(ctx, c, self.result, |x| {
            let min = min_normal(x.kind)?;
            let f = x.to_f64();
            Some(f.is_finite() && f.abs() >= min)
        })
    }
}
