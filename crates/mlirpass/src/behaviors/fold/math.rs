//! math 方言的折叠与常量物化（MLIR `MathOps.cpp`）。
//!
//! 超越函数只对 f32 / f64 折叠，直接调用 C 库的 libm（与 MLIR 相同的实现，结果逐位一致；Rust 标准库的
//! `acosh` 等不是 libm 的实现，`erf` 也没有）。取整、绝对值、`copysign` 对所有能表示的格式精确地算。

use mlircontext::{ApFloat, ApInt, Attribute, Const, FloatKind, OpId, Scalar, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, math, ub};

use alloc::vec::Vec;

use super::arith::{attr, binary, bool_scalar, filled, int_width, konst, min_normal, poisoned, unary};
use super::{Fold, FoldTable, Folded};

/// C 库的 libm
mod libm {
    unsafe extern "C" {
        pub(super) safe fn acos(x: f64) -> f64;
        pub(super) safe fn acosf(x: f32) -> f32;
        pub(super) safe fn acosh(x: f64) -> f64;
        pub(super) safe fn acoshf(x: f32) -> f32;
        pub(super) safe fn asin(x: f64) -> f64;
        pub(super) safe fn asinf(x: f32) -> f32;
        pub(super) safe fn asinh(x: f64) -> f64;
        pub(super) safe fn asinhf(x: f32) -> f32;
        pub(super) safe fn atan(x: f64) -> f64;
        pub(super) safe fn atan2(x: f64, y: f64) -> f64;
        pub(super) safe fn atan2f(x: f32, y: f32) -> f32;
        pub(super) safe fn atanf(x: f32) -> f32;
        pub(super) safe fn atanh(x: f64) -> f64;
        pub(super) safe fn atanhf(x: f32) -> f32;
        pub(super) safe fn cbrt(x: f64) -> f64;
        pub(super) safe fn cbrtf(x: f32) -> f32;
        pub(super) safe fn cos(x: f64) -> f64;
        pub(super) safe fn cosf(x: f32) -> f32;
        pub(super) safe fn cosh(x: f64) -> f64;
        pub(super) safe fn coshf(x: f32) -> f32;
        pub(super) safe fn erf(x: f64) -> f64;
        pub(super) safe fn erfc(x: f64) -> f64;
        pub(super) safe fn erfcf(x: f32) -> f32;
        pub(super) safe fn erff(x: f32) -> f32;
        pub(super) safe fn exp(x: f64) -> f64;
        pub(super) safe fn exp2(x: f64) -> f64;
        pub(super) safe fn exp2f(x: f32) -> f32;
        pub(super) safe fn expf(x: f32) -> f32;
        pub(super) safe fn expm1(x: f64) -> f64;
        pub(super) safe fn expm1f(x: f32) -> f32;
        pub(super) safe fn log(x: f64) -> f64;
        pub(super) safe fn log10(x: f64) -> f64;
        pub(super) safe fn log10f(x: f32) -> f32;
        pub(super) safe fn log1p(x: f64) -> f64;
        pub(super) safe fn log1pf(x: f32) -> f32;
        pub(super) safe fn log2(x: f64) -> f64;
        pub(super) safe fn log2f(x: f32) -> f32;
        pub(super) safe fn logf(x: f32) -> f32;
        pub(super) safe fn pow(x: f64, y: f64) -> f64;
        pub(super) safe fn powf(x: f32, y: f32) -> f32;
        pub(super) safe fn round(x: f64) -> f64;
        pub(super) safe fn roundf(x: f32) -> f32;
        pub(super) safe fn sin(x: f64) -> f64;
        pub(super) safe fn sinf(x: f32) -> f32;
        pub(super) safe fn sinh(x: f64) -> f64;
        pub(super) safe fn sinhf(x: f32) -> f32;
        pub(super) safe fn sqrt(x: f64) -> f64;
        pub(super) safe fn sqrtf(x: f32) -> f32;
        pub(super) safe fn tan(x: f64) -> f64;
        pub(super) safe fn tanf(x: f32) -> f32;
        pub(super) safe fn tanh(x: f64) -> f64;
        pub(super) safe fn tanhf(x: f32) -> f32;
        pub(super) safe fn trunc(x: f64) -> f64;
        pub(super) safe fn truncf(x: f32) -> f32;
    }
}

pub(super) fn register(t: &mut FoldTable) {
    t.add::<math::AbsF>().add::<math::AbsIOp>().add::<math::AcosOp>().add::<math::AcoshOp>();
    t.add::<math::AsinOp>().add::<math::AsinhOp>().add::<math::Atan2Op>().add::<math::AtanOp>();
    t.add::<math::AtanhOp>().add::<math::CbrtOp>().add::<math::CeilOp>().add::<math::CopySignOp>();
    t.add::<math::CosOp>().add::<math::CoshOp>().add::<math::CountLeadingZerosOp>().add::<math::CountTrailingZerosOp>();
    t.add::<math::CtPopOp>().add::<math::ErfOp>().add::<math::ErfcOp>().add::<math::Exp2Op>();
    t.add::<math::ExpM1Op>().add::<math::ExpOp>().add::<math::FPowIOp>().add::<math::FloorOp>();
    t.add::<math::IPowIOp>().add::<math::IsFiniteOp>().add::<math::IsInfOp>().add::<math::IsNaNOp>();
    t.add::<math::IsNormalOp>().add::<math::Log10Op>().add::<math::Log1pOp>().add::<math::Log2Op>();
    t.add::<math::LogOp>().add::<math::PowFOp>().add::<math::RoundEvenOp>().add::<math::RoundOp>();
    t.add::<math::RsqrtOp>().add::<math::SinOp>().add::<math::SincosOp>().add::<math::SinhOp>();
    t.add::<math::SqrtOp>().add::<math::TanOp>().add::<math::TanhOp>().add::<math::TruncOp>();
    // `MathDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
    t.materialize_with::<ub::PoisonOp>("math");
    t.materialize_with::<arith::Constant>("math");
}

/// f32 / f64 的一元 libm 函数；`skip` 成立的输入不折叠
fn libm1(c: &[Option<Attribute<'static>>], out: &Type<'static>, f64_fn: impl Fn(f64) -> f64, f32_fn: impl Fn(f32) -> f32, skip: impl Fn(ApFloat) -> bool) -> Option<Vec<Folded>> {
    unary(c, out, |s| {
        let x = s.float()?;
        if skip(x) {
            return None;
        }
        Some(Scalar::Float(match x.kind {
            FloatKind::F64 => ApFloat::from_f64(FloatKind::F64, f64_fn(x.to_f64()))?,
            FloatKind::F32 => from_f32(f32_fn(x.to_f64() as f32)),
            _ => return None,
        }))
    })
}

/// f32 / f64 的二元 libm 函数
fn libm2(c: &[Option<Attribute<'static>>], out: &Type<'static>, f64_fn: impl Fn(f64, f64) -> f64, f32_fn: impl Fn(f32, f32) -> f32) -> Option<Vec<Folded>> {
    binary(c, out, |a, b| {
        let (x, y) = (a.float()?, b.float()?);
        Some(Scalar::Float(match x.kind {
            FloatKind::F64 => ApFloat::from_f64(FloatKind::F64, f64_fn(x.to_f64(), y.to_f64()))?,
            FloatKind::F32 => from_f32(f32_fn(x.to_f64() as f32, y.to_f64() as f32)),
            _ => return None,
        }))
    })
}

/// f32 原样（保留 NaN 的位）
fn from_f32(x: f32) -> ApFloat {
    ApFloat {
        kind: FloatKind::F32,
        bits: u64::from(x.to_bits()),
    }
}

/// 负数（含 -0）：log / sqrt 一类不折
fn negative(x: ApFloat) -> bool {
    x.is_negative()
}

fn never(_: ApFloat) -> bool {
    false
}

/// 精确的浮点运算（取整等）：在 f64 里算再放回原格式；NaN 变成 quiet NaN
fn exact(c: &[Option<Attribute<'static>>], out: &Type<'static>, f: fn(f64) -> f64) -> Option<Vec<Folded>> {
    unary(c, out, |s| {
        let x = s.float()?;
        Some(Scalar::Float(if x.is_nan() { x.quieted() } else { ApFloat::from_f64(x.kind, f(x.to_f64()))? }))
    })
}

impl<'a> Fold<'a> for math::AcosOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::acos, libm::acosf, never)
    }
}

impl<'a> Fold<'a> for math::AcoshOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::acosh, libm::acoshf, never)
    }
}

impl<'a> Fold<'a> for math::AsinOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::asin, libm::asinf, never)
    }
}

impl<'a> Fold<'a> for math::AsinhOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::asinh, libm::asinhf, never)
    }
}

impl<'a> Fold<'a> for math::AtanOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::atan, libm::atanf, never)
    }
}

impl<'a> Fold<'a> for math::AtanhOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::atanh, libm::atanhf, never)
    }
}

impl<'a> Fold<'a> for math::CbrtOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::cbrt, libm::cbrtf, never)
    }
}

impl<'a> Fold<'a> for math::CosOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::cos, libm::cosf, never)
    }
}

impl<'a> Fold<'a> for math::CoshOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::cosh, libm::coshf, never)
    }
}

impl<'a> Fold<'a> for math::SinOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::sin, libm::sinf, never)
    }
}

impl<'a> Fold<'a> for math::SinhOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::sinh, libm::sinhf, never)
    }
}

impl<'a> Fold<'a> for math::ErfOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::erf, libm::erff, never)
    }
}

impl<'a> Fold<'a> for math::ErfcOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::erfc, libm::erfcf, never)
    }
}

impl<'a> Fold<'a> for math::LogOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::log, libm::logf, negative)
    }
}

impl<'a> Fold<'a> for math::Log2Op {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::log2, libm::log2f, negative)
    }
}

impl<'a> Fold<'a> for math::Log10Op {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::log10, libm::log10f, negative)
    }
}

impl<'a> Fold<'a> for math::SqrtOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::sqrt, libm::sqrtf, negative)
    }
}

impl<'a> Fold<'a> for math::ExpOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::exp, libm::expf, never)
    }
}

impl<'a> Fold<'a> for math::Exp2Op {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::exp2, libm::exp2f, never)
    }
}

impl<'a> Fold<'a> for math::ExpM1Op {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::expm1, libm::expm1f, never)
    }
}

impl<'a> Fold<'a> for math::TanOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::tan, libm::tanf, never)
    }
}

impl<'a> Fold<'a> for math::TanhOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::tanh, libm::tanhf, never)
    }
}

impl<'a> Fold<'a> for math::RoundOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::round, libm::roundf, never)
    }
}

impl<'a> Fold<'a> for math::TruncOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::trunc, libm::truncf, never)
    }
}

impl<'a> Fold<'a> for math::Log1pOp {
    /// 1 + x 是负数时不折（在 x 的格式里算）
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, libm::log1p, libm::log1pf, |x| match x.kind {
            FloatKind::F32 => (x.to_f64() as f32 + 1.0).is_sign_negative(),
            _ => (x.to_f64() + 1.0).is_sign_negative(),
        })
    }
}

impl<'a> Fold<'a> for math::RsqrtOp {
    /// 1 / sqrt(x)，除法在 x 的格式里做；负数不折
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm1(c, &self.result, |x| 1.0 / libm::sqrt(x), |x| 1.0 / libm::sqrtf(x), negative)
    }
}

impl<'a> Fold<'a> for math::PowFOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        libm2(c, &self.result, libm::pow, libm::powf)
    }
}

impl<'a> Fold<'a> for math::Atan2Op {
    /// 两边都是 0 时得 NaN（任何格式）
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if let (Some(a), Some(b)) = (konst(c, 0), konst(c, 1))
            && a.is_splat()
            && b.is_splat()
            && let (Some(x), Some(y)) = (a.values[0].float(), b.values[0].float())
            && x.is_zero()
            && y.is_zero()
        {
            return filled(Scalar::Float(ApFloat::nan(x.kind)), &self.result);
        }
        binary(c, &self.result, |a, b| {
            let (x, y) = (a.float()?, b.float()?);
            if x.is_zero() && y.is_zero() {
                return Some(Scalar::Float(ApFloat::nan(x.kind)));
            }
            Some(Scalar::Float(match x.kind {
                FloatKind::F64 => ApFloat::from_f64(FloatKind::F64, libm::atan2(x.to_f64(), y.to_f64()))?,
                FloatKind::F32 => from_f32(libm::atan2f(x.to_f64() as f32, y.to_f64() as f32)),
                _ => return None,
            }))
        })
    }
}

impl<'a> Fold<'a> for math::SincosOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let mut sin = libm1(c, &self.sin, libm::sin, libm::sinf, never)?;
        let cos = libm1(c, &self.cos, libm::cos, libm::cosf, never)?;
        sin.extend(cos);
        Some(sin)
    }
}

impl<'a> Fold<'a> for math::AbsF {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        unary(c, &self.result, |s| {
            let x = s.float()?;
            Some(Scalar::Float(if x.is_negative() { x.neg() } else { x }))
        })
    }
}

impl<'a> Fold<'a> for math::CopySignOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        binary(c, &self.result, |a, b| {
            let (x, y) = (a.float()?, b.float()?);
            Some(Scalar::Float(if x.is_negative() != y.is_negative() { x.neg() } else { x }))
        })
    }
}

impl<'a> Fold<'a> for math::CeilOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        exact(c, &self.result, f64::ceil)
    }
}

impl<'a> Fold<'a> for math::FloorOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        exact(c, &self.result, f64::floor)
    }
}

impl<'a> Fold<'a> for math::RoundEvenOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        exact(c, &self.result, f64::round_ties_even)
    }
}

impl<'a> Fold<'a> for math::AbsIOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        unary(c, &self.result, |s| {
            let x = s.int()?;
            Some(Scalar::Int(if x.is_negative() { x.neg() } else { x }))
        })
    }
}

/// 位计数：结果与操作数同位宽
fn count(c: &[Option<Attribute<'static>>], out: &Type<'static>, f: fn(ApInt) -> u32) -> Option<Vec<Folded>> {
    let w = int_width(out)?;
    unary(c, out, |s| Some(Scalar::Int(ApInt::new(w, i128::from(f(s.int()?))))))
}

impl<'a> Fold<'a> for math::CountLeadingZerosOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        count(c, &self.result, ApInt::count_leading_zeros)
    }
}

impl<'a> Fold<'a> for math::CountTrailingZerosOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        count(c, &self.result, ApInt::count_trailing_zeros)
    }
}

impl<'a> Fold<'a> for math::CtPopOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        count(c, &self.result, ApInt::popcount)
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
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let w = int_width(&self.result)?;
        binary(c, &self.result, |a, b| Some(Scalar::Int(ipow(a.int()?, b.int()?, w)?)))
    }
}

impl<'a> Fold<'a> for math::FPowIOp {
    /// 指数能精确地表示成底数的格式时，用 pow / powf 算（只 f32 / f64）
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if let Some(p) = poisoned(c, 2) {
            return Some(p);
        }
        let (a, b) = (konst(c, 0)?, konst(c, 1)?);
        if a.elements != b.elements {
            return None;
        }
        let f = |x: Scalar, n: Scalar| -> Option<Scalar> {
            let (x, n) = (x.float()?, n.int()?.signed());
            let e = n as f64;
            if e as i128 != n || ApFloat::from_f64(x.kind, e)?.to_f64() != e {
                return None;
            }
            Some(Scalar::Float(match x.kind {
                FloatKind::F64 => ApFloat::from_f64(FloatKind::F64, libm::pow(x.to_f64(), e))?,
                FloatKind::F32 => from_f32(libm::powf(x.to_f64() as f32, e as f32)),
                _ => return None,
            }))
        };
        let values = if a.is_splat() && b.is_splat() {
            alloc::vec![f(a.values[0], b.values[0])?]
        } else {
            (0..a.ty.element_count()?).map(|i| f(a.at(i), b.at(i))).collect::<Option<Vec<_>>>()?
        };
        attr(Const {
            ty: self.result.clone(),
            values,
            elements: a.elements,
        })
    }
}

/// is_finite 一类：标量或 splat 的浮点常量判一个性质
fn classify(c: &[Option<Attribute<'static>>], out: &Type<'static>, f: impl Fn(ApFloat) -> Option<bool>) -> Option<Vec<Folded>> {
    let k = konst(c, 0)?;
    if k.elements && !k.is_splat() {
        return None;
    }
    filled(bool_scalar(f(k.values.first()?.float()?)?), out)
}

impl<'a> Fold<'a> for math::IsFiniteOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        classify(c, &self.result, |x| Some(!x.is_nan() && !x.is_inf()))
    }
}

impl<'a> Fold<'a> for math::IsInfOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        classify(c, &self.result, |x| Some(x.is_inf()))
    }
}

impl<'a> Fold<'a> for math::IsNaNOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        classify(c, &self.result, |x| Some(x.is_nan()))
    }
}

impl<'a> Fold<'a> for math::IsNormalOp {
    /// 有限、非零、不是非规格数（格式不在 `min_normal` 的表里不折）
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        classify(c, &self.result, |x| {
            let min = min_normal(x.kind)?;
            let f = x.to_f64();
            Some(f.is_finite() && f.abs() >= min)
        })
    }
}
