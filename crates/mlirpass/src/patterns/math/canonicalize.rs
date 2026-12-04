use mlirformat::{math, FloatKind, Type};

use crate::ArithFolder as Folder;
use crate::{Fold, Folded};
use mlirformat::{ApFloat, ApInt, Const, Scalar};

macro_rules! cmath {
    (exact: $($e:ident $ef:ident),*; portable: $($p:ident $pf:ident),*; inexact: $($f:ident $ff:ident),*;) => {
        #[cfg(feature = "std")]
        mod c {
            unsafe extern "C" {
                $(pub safe fn $f(x: f64) -> f64; pub safe fn $ff(x: f32) -> f32;)*
                pub safe fn atan2(y: f64, x: f64) -> f64;
                pub safe fn atan2f(y: f32, x: f32) -> f32;
                pub safe fn pow(x: f64, y: f64) -> f64;
                pub safe fn cbrt(x: f64) -> f64;
                pub safe fn cbrtf(x: f32) -> f32;
                pub safe fn powf(x: f32, y: f32) -> f32;
            }
        }

        /// The unary math ops folded through a C math function of their name
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Libm {
            $($e,)*
            $($p,)*
            cbrt,
            $($f,)*
        }

        /// `f`'s functions (f64, f32) and whether they are exact
        fn cmath(f: Libm) -> Option<(fn(f64) -> f64, fn(f32) -> f32, bool)> {
            match f {
                $(Libm::$e => Some((libm::$e, libm::$ef, true)),)*
                $(Libm::$p => Some((libm::$p, libm::$pf, false)),)*
                #[cfg(feature = "std")]
                Libm::cbrt => Some((|x| c::cbrt(x), |x| c::cbrtf(x), false)),
                $(#[cfg(feature = "std")]
                Libm::$f => Some((|x| c::$f(x), |x| c::$ff(x), false)),)*
                #[allow(unreachable_patterns)]
                _ => None,
            }
        }

        /// atan2's functions (`atan2`) or pow's
        #[cfg(feature = "std")]
        fn cmath2(atan2: bool) -> Option<(fn(f64, f64) -> f64, fn(f32, f32) -> f32)> {
            if atan2 { Some((|y, x| c::atan2(y, x), |y, x| c::atan2f(y, x))) } else { Some((|x, y| c::pow(x, y), |x, y| c::powf(x, y))) }
        }

        #[cfg(not(feature = "std"))]
        fn cmath2(_: bool) -> Option<(fn(f64, f64) -> f64, fn(f32, f32) -> f32)> {
            None
        }
    };
}

cmath! {
    exact: sqrt sqrtf, round roundf, trunc truncf;
    // Folded with the libm crate, not the host's C library: mlir-opt's fixtures come from glibc, whose
    // `expm1f(1)` is 1.71828175 as libm's (fdlibm's) is; macOS's rounds it to 1.71828187.
    portable: expm1 expm1f;
    inexact: acos acosf, acosh acoshf, asin asinf, asinh asinhf, atan atanf, atanh atanhf, cos cosf, cosh coshf,
        sin sinf, sinh sinhf, erf erff, erfc erfcf, log logf, log2 log2f, log10 log10f, log1p log1pf, exp expf,
        exp2 exp2f, tan tanf, tanh tanhf;
}

/// The math ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum MathFold {
    Absf,
    Ceil,
    Floor,
    Roundeven,
    Copysign,
    Absi,
    Ctlz,
    Cttz,
    Ctpop,
    Ipowi,
    Rsqrt,
    Fpowi,
    Sincos,
    Isfinite,
    Isinf,
    Isnan,
    Isnormal,
    Atan2,
    Powf,
    Libm(Libm),
}

crate::patterns::canonicalize::op_folds!(implement_folds, Folder::fold_math;
    math::AbsF => MathFold::Absf,
    math::CeilOp => MathFold::Ceil,
    math::FloorOp => MathFold::Floor,
    math::RoundEvenOp => MathFold::Roundeven,
    math::CopySignOp => MathFold::Copysign,
    math::AbsIOp => MathFold::Absi,
    math::CountLeadingZerosOp => MathFold::Ctlz,
    math::CountTrailingZerosOp => MathFold::Cttz,
    math::CtPopOp => MathFold::Ctpop,
    math::IPowIOp => MathFold::Ipowi,
    math::RsqrtOp => MathFold::Rsqrt,
    math::FPowIOp => MathFold::Fpowi,
    math::SincosOp => MathFold::Sincos,
    math::IsFiniteOp => MathFold::Isfinite,
    math::IsInfOp => MathFold::Isinf,
    math::IsNaNOp => MathFold::Isnan,
    math::IsNormalOp => MathFold::Isnormal,
    math::Atan2Op => MathFold::Atan2,
    math::PowFOp => MathFold::Powf,
    math::SqrtOp => MathFold::Libm(Libm::sqrt),
    math::RoundOp => MathFold::Libm(Libm::round),
    math::TruncOp => MathFold::Libm(Libm::trunc),
    math::ExpM1Op => MathFold::Libm(Libm::expm1),
    math::AcosOp => MathFold::Libm(Libm::acos),
    math::AcoshOp => MathFold::Libm(Libm::acosh),
    math::AsinOp => MathFold::Libm(Libm::asin),
    math::AsinhOp => MathFold::Libm(Libm::asinh),
    math::AtanOp => MathFold::Libm(Libm::atan),
    math::AtanhOp => MathFold::Libm(Libm::atanh),
    math::CosOp => MathFold::Libm(Libm::cos),
    math::CoshOp => MathFold::Libm(Libm::cosh),
    math::SinOp => MathFold::Libm(Libm::sin),
    math::SinhOp => MathFold::Libm(Libm::sinh),
    math::ErfOp => MathFold::Libm(Libm::erf),
    math::ErfcOp => MathFold::Libm(Libm::erfc),
    math::LogOp => MathFold::Libm(Libm::log),
    math::Log2Op => MathFold::Libm(Libm::log2),
    math::Log10Op => MathFold::Libm(Libm::log10),
    math::Log1pOp => MathFold::Libm(Libm::log1p),
    math::ExpOp => MathFold::Libm(Libm::exp),
    math::Exp2Op => MathFold::Libm(Libm::exp2),
    math::TanOp => MathFold::Libm(Libm::tan),
    math::TanhOp => MathFold::Libm(Libm::tanh),
    math::CbrtOp => MathFold::Libm(Libm::cbrt),
);

trait FloatFolds: Sized {
    fn through(self, f: fn(f64) -> f64, ff: fn(f32) -> f32) -> Option<Self>;
    fn through2(self, o: Self, f: fn(f64, f64) -> f64, ff: fn(f32, f32) -> f32) -> Option<Self>;
    fn integral(self, round: fn(f64) -> f64) -> Option<Self>;
    fn is_normal(self) -> Option<bool>;
}

trait IntFolds: Sized {
    fn ipowi(self, power: Self) -> Option<Self>;
}

impl FloatFolds for ApFloat {
    fn through(self, f: fn(f64) -> f64, ff: fn(f32) -> f32) -> Option<ApFloat> {
        match self.kind {
            FloatKind::F64 => ApFloat::from_bits(FloatKind::F64, f(f64::from_bits(self.bits)).to_bits()),
            FloatKind::F32 => ApFloat::from_bits(FloatKind::F32, ff(f32::from_bits(self.bits as u32)).to_bits().into()),
            _ => None,
        }
    }

    fn through2(self, o: ApFloat, f: fn(f64, f64) -> f64, ff: fn(f32, f32) -> f32) -> Option<ApFloat> {
        match (self.kind, o.kind) {
            (FloatKind::F64, FloatKind::F64) => ApFloat::from_bits(FloatKind::F64, f(f64::from_bits(self.bits), f64::from_bits(o.bits)).to_bits()),
            (FloatKind::F32, FloatKind::F32) => ApFloat::from_bits(FloatKind::F32, ff(f32::from_bits(self.bits as u32), f32::from_bits(o.bits as u32)).to_bits().into()),
            _ => None,
        }
    }

    fn integral(self, round: fn(f64) -> f64) -> Option<ApFloat> {
        if self.is_nan() {
            return Some(self.quieted());
        }
        ApFloat::from_f64(self.kind, round(self.to_f64()))
    }

    fn is_normal(self) -> Option<bool> {
        let (exp, mant) = crate::float_layout(self.kind)?;
        let e = (self.bits >> mant) & ((1 << exp) - 1);
        Some(e != 0 && e != (1 << exp) - 1)
    }
}

impl IntFolds for ApInt {
    fn ipowi(self, power: ApInt) -> Option<ApInt> {
        let w = self.width;
        let (zero, one, minus_one) = (ApInt::zero(w), ApInt::new(w, 1), ApInt::new(w, -1));
        if power.is_zero() {
            return Some(one);
        }
        if power.is_negative() {
            return match () {
                _ if self.is_zero() => None,
                _ if self == one => Some(one),
                _ if self != minus_one => Some(zero),
                _ if power.bits() & 1 == 1 => Some(minus_one),
                _ => Some(one),
            };
        }
        let (mut result, mut base, mut p) = (one, self, power);
        loop {
            if p.bits() & 1 == 1 {
                result = result.mul(base);
            }
            p = p.lshr(1);
            if p.is_zero() {
                return Some(result);
            }
            base = base.mul(base);
        }
    }
}

impl<'x, 'a> Folder<'x, 'a> {
    fn float_unary(&self, f: impl Fn(ApFloat) -> Option<ApFloat>) -> Fold<'a> {
        self.unary(self.ty(), |s| Some(Scalar::Float(f(s.float()?)?)))
    }

    fn int_unary(&self, f: impl Fn(ApInt) -> ApInt) -> Fold<'a> {
        self.unary(self.ty(), |s| Some(Scalar::Int(f(s.int()?))))
    }

    fn classify(&self, f: impl Fn(ApFloat) -> Option<bool>) -> Fold<'a> {
        let Some(c) = self.cst(0).filter(Const::is_splat) else { return Fold::Failed };
        let Some(a) = c.as_float() else { return Fold::Failed };
        let ty: Type<'a> = self.ty();
        let Some(v) = f(a) else { return Fold::Failed };
        let bit = Scalar::Int(ApInt::new(1, i128::from(v)));
        Fold::from(Folded::Attr(if c.elements { Const::splat(bit, ty).into() } else { Const::scalar(bit, ty).into() }))
    }

    fn fold_math(b: &mut crate::Body<'a>, op: crate::OpId, c: &[Option<mlirformat::Attribute<'a>>], kind: MathFold) -> Fold<'a> {
        Folder { b, op, c }.math(kind)
    }

    fn math(&mut self, kind: MathFold) -> Fold<'a> {
        match kind {
            MathFold::Absf => self.float_unary(|a| Some(if a.is_negative() { a.neg() } else { a })),
            MathFold::Ceil => self.float_unary(|a| a.integral(libm::ceil)),
            MathFold::Floor => self.float_unary(|a| a.integral(libm::floor)),
            MathFold::Roundeven => self.float_unary(|a| a.integral(libm::rint)),
            MathFold::Copysign => self.binary(None, |a, b| {
                let (a, b) = (a.float()?, b.float()?);
                Some(Scalar::Float(if a.is_negative() != b.is_negative() { a.neg() } else { a }))
            }).map(Folded::Attr).into(),
            MathFold::Absi => self.int_unary(|a| if a.is_negative() { a.neg() } else { a }),
            MathFold::Ctlz => self.int_unary(|a| ApInt::new(a.width, a.count_leading_zeros().into())),
            MathFold::Cttz => self.int_unary(|a| ApInt::new(a.width, a.count_trailing_zeros().into())),
            MathFold::Ctpop => self.int_unary(|a| ApInt::new(a.width, a.popcount().into())),
            MathFold::Ipowi => self.binary(None, |a, b| Some(Scalar::Int(a.int().filter(|a| a.width != 1)?.ipowi(b.int()?)?))).map(Folded::Attr).into(),
            MathFold::Rsqrt => self.float_unary(|a| match a.kind {
                _ if a.is_negative() => None,
                FloatKind::F64 => ApFloat::from_bits(FloatKind::F64, (1.0 / libm::sqrt(f64::from_bits(a.bits))).to_bits()),
                FloatKind::F32 => ApFloat::from_bits(FloatKind::F32, (1.0 / libm::sqrtf(f32::from_bits(a.bits as u32))).to_bits().into()),
                _ => None,
            }),
            MathFold::Fpowi => {
                let Some((f, ff)) = cmath2(false) else { return Fold::Failed };
                let (Some(l), Some(r)) = (self.cst(0), self.cst(1)) else { return Fold::Failed };
                if l.elements != r.elements || l.ty.shape() != r.ty.shape() {
                    return Fold::Failed;
                }
                let n = if l.is_splat() && r.is_splat() { 1 } else { l.values.len().max(r.values.len()) };
                let pow = |a: Scalar, b: Scalar| -> Option<Scalar> {
                    let (a, e) = (a.float()?, b.int()?.signed());
                    let exp = match a.kind {
                        FloatKind::F64 => ((e as f64) as i128 == e).then(|| e as f64)?,
                        FloatKind::F32 => ((e as f32) as i128 == e).then(|| f64::from(e as f32))?,
                        _ => return None,
                    };
                    Some(Scalar::Float(a.through2(ApFloat::from_f64(a.kind, exp)?, f, ff)?))
                };
                let Some(values) = (0..n).map(|i| pow(l.at(i), r.at(i))).collect::<Option<alloc::vec::Vec<_>>>() else { return Fold::Failed };
                Folded::Attr(Const { ty: l.ty.clone(), values, elements: l.elements }.into()).into()
            }
            MathFold::Sincos => {
                let (Some((sin, sinf, _)), Some((cos, cosf, _))) = (cmath(Libm::sin), cmath(Libm::cos)) else { return Fold::Failed };
                let ty = self.ty();
                let folded = |f: fn(f64) -> f64, ff: fn(f32) -> f32| match self.unary(ty.clone(), |x| Some(Scalar::Float(x.float()?.through(f, ff)?))) {
                    Fold::Results(r) => r.into_iter().next(),
                    _ => None,
                };
                match (folded(sin, sinf), folded(cos, cosf)) {
                    (Some(s), Some(c)) => Fold::Results(alloc::vec![s, c]),
                    _ => Fold::Failed,
                }
            }
            MathFold::Isfinite => self.classify(|a| Some(!a.is_nan() && !a.is_inf())),
            MathFold::Isinf => self.classify(|a| Some(a.is_inf())),
            MathFold::Isnan => self.classify(|a| Some(a.is_nan())),
            MathFold::Isnormal => self.classify(ApFloat::is_normal),
            MathFold::Atan2 | MathFold::Powf => {
                let atan2 = kind == MathFold::Atan2;
                let Some((f, ff)) = cmath2(atan2) else { return Fold::Failed };
                self.binary(None, |a, b| {
                    let (a, b) = (a.float()?, b.float()?);
                    if atan2 && a.is_zero() && b.is_zero() {
                        return Some(Scalar::Float(ApFloat::nan(a.kind)));
                    }
                    Some(Scalar::Float(a.through2(b, f, ff)?))
                })
                .map(Folded::Attr)
                .into()
            }
            MathFold::Libm(op) => {
                let Some((f, ff, exact)) = cmath(op) else { return Fold::Failed };
                let refuses = |a: ApFloat| match op {
                    Libm::log | Libm::log2 | Libm::log10 | Libm::sqrt => a.is_negative(),
                    Libm::log1p => match a.kind {
                        FloatKind::F64 => (f64::from_bits(a.bits) + 1.0).is_sign_negative(),
                        _ => (f32::from_bits(a.bits as u32) + 1.0).is_sign_negative(),
                    },
                    _ => false,
                };
                self.float_unary(|a| match () {
                    _ if refuses(a) => None,
                    _ if exact && a.is_nan() && matches!(a.kind, FloatKind::F32 | FloatKind::F64) => Some(a.quieted()),
                    _ => a.through(f, ff),
                })
            }
        }
    }
}
