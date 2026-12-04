//! The folds of math's ops (upstream `MathOps.cpp`): of constant operands, through the C math
//! functions of their names (the exact ones through the libm crate, the others through the host's
//! C library, with std only, as upstream through the host's)

use mlircontext::{ApFloat, ApInt, Const, FloatKind, Registry, Scalar, Type};

use crate::dialects::arith::{float_layout, Folder};
use crate::rewrite::{FoldResult, Folded};

// writes the C functions, the enum of the unary ops folded through one, and a `match` that calls
// it: no function pointer (user 2026-12-04)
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
        pub(super) enum Libm {
            $($e,)*
            $($p,)*
            cbrt,
            $($f,)*
        }

        /// Whether `f` is exact (its result the same on every C library)
        fn exact(f: Libm) -> bool {
            matches!(f, $(Libm::$e)|*)
        }

        /// `f` of `a` (`None` outside: no such function here, without std)
        fn apply(f: Libm, a: ApFloat) -> Option<Option<ApFloat>> {
            #[allow(unreachable_patterns)]
            Some(match f {
                $(Libm::$e => a.through(libm::$e, libm::$ef),)*
                $(Libm::$p => a.through(libm::$p, libm::$pf),)*
                #[cfg(feature = "std")]
                Libm::cbrt => a.through(c::cbrt, c::cbrtf),
                $(#[cfg(feature = "std")]
                Libm::$f => a.through(c::$f, c::$ff),)*
                _ => return None,
            })
        }

        /// atan2 (`atan2`) or pow of `a` and `b`
        #[cfg(feature = "std")]
        fn apply2(atan2: bool, a: ApFloat, b: ApFloat) -> Option<Option<ApFloat>> {
            Some(if atan2 { a.through2(b, c::atan2, c::atan2f) } else { a.through2(b, c::pow, c::powf) })
        }

        #[cfg(not(feature = "std"))]
        fn apply2(_: bool, _: ApFloat, _: ApFloat) -> Option<Option<ApFloat>> {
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
pub(super) enum MathFold {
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


trait FloatFolds: Sized {
    fn through(self, f: impl Fn(f64) -> f64, ff: impl Fn(f32) -> f32) -> Option<Self>;
    fn through2(self, o: Self, f: impl Fn(f64, f64) -> f64, ff: impl Fn(f32, f32) -> f32) -> Option<Self>;
    fn integral(self, round: impl Fn(f64) -> f64) -> Option<Self>;
    fn is_normal(self) -> Option<bool>;
}

trait IntFolds: Sized {
    fn ipowi(self, power: Self) -> Option<Self>;
}

impl FloatFolds for ApFloat {
    fn through(self, f: impl Fn(f64) -> f64, ff: impl Fn(f32) -> f32) -> Option<ApFloat> {
        match self.kind {
            FloatKind::F64 => ApFloat::from_bits(FloatKind::F64, f(f64::from_bits(self.bits)).to_bits()),
            FloatKind::F32 => ApFloat::from_bits(FloatKind::F32, ff(f32::from_bits(self.bits as u32)).to_bits().into()),
            _ => None,
        }
    }

    fn through2(self, o: ApFloat, f: impl Fn(f64, f64) -> f64, ff: impl Fn(f32, f32) -> f32) -> Option<ApFloat> {
        match (self.kind, o.kind) {
            (FloatKind::F64, FloatKind::F64) => ApFloat::from_bits(FloatKind::F64, f(f64::from_bits(self.bits), f64::from_bits(o.bits)).to_bits()),
            (FloatKind::F32, FloatKind::F32) => ApFloat::from_bits(FloatKind::F32, ff(f32::from_bits(self.bits as u32), f32::from_bits(o.bits as u32)).to_bits().into()),
            _ => None,
        }
    }

    fn integral(self, round: impl Fn(f64) -> f64) -> Option<ApFloat> {
        if self.is_nan() {
            return Some(self.quieted());
        }
        ApFloat::from_f64(self.kind, round(self.to_f64()))
    }

    fn is_normal(self) -> Option<bool> {
        let (exp, mant) = float_layout(self.kind)?;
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

impl<'x, 'a, O: Registry> Folder<'x, 'a, O> {
    fn float_unary(&self, f: impl Fn(ApFloat) -> Option<ApFloat>) -> FoldResult<'a> {
        self.unary(self.ty(), |s| Some(Scalar::Float(f(s.float()?)?)))
    }

    fn int_unary(&self, f: impl Fn(ApInt) -> ApInt) -> FoldResult<'a> {
        self.unary(self.ty(), |s| Some(Scalar::Int(f(s.int()?))))
    }

    fn classify(&self, f: impl Fn(ApFloat) -> Option<bool>) -> FoldResult<'a> {
        let Some(c) = self.cst(0).filter(Const::is_splat) else { return FoldResult::Failed };
        let Some(a) = c.as_float() else { return FoldResult::Failed };
        let ty: Type<'a> = self.ty();
        let Some(v) = f(a) else { return FoldResult::Failed };
        let bit = Scalar::Int(ApInt::new(1, i128::from(v)));
        FoldResult::from(Folded::Attr(if c.elements { Const::splat(bit, ty).into() } else { Const::scalar(bit, ty).into() }))
    }

    pub(super) fn math(&mut self, kind: MathFold) -> FoldResult<'a> {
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
                if apply2(false, ApFloat::nan(FloatKind::F64), ApFloat::nan(FloatKind::F64)).is_none() {
                    return FoldResult::Failed;
                }
                let (Some(l), Some(r)) = (self.cst(0), self.cst(1)) else { return FoldResult::Failed };
                if l.elements != r.elements || l.ty.shape() != r.ty.shape() {
                    return FoldResult::Failed;
                }
                let n = if l.is_splat() && r.is_splat() { 1 } else { l.values.len().max(r.values.len()) };
                let pow = |a: Scalar, b: Scalar| -> Option<Scalar> {
                    let (a, e) = (a.float()?, b.int()?.signed());
                    let exp = match a.kind {
                        FloatKind::F64 => ((e as f64) as i128 == e).then(|| e as f64)?,
                        FloatKind::F32 => ((e as f32) as i128 == e).then(|| f64::from(e as f32))?,
                        _ => return None,
                    };
                    Some(Scalar::Float(apply2(false, a, ApFloat::from_f64(a.kind, exp)?)??))
                };
                let Some(values) = (0..n).map(|i| pow(l.at(i), r.at(i))).collect::<Option<alloc::vec::Vec<_>>>() else { return FoldResult::Failed };
                Folded::Attr(Const { ty: l.ty.clone(), values, elements: l.elements }.into()).into()
            }
            MathFold::Sincos => {
                let ty = self.ty();
                let folded = |f: Libm| match self.unary(ty.clone(), |x| Some(Scalar::Float(apply(f, x.float()?)??))) {
                    FoldResult::Results(r) => r.into_iter().next(),
                    _ => None,
                };
                match (folded(Libm::sin), folded(Libm::cos)) {
                    (Some(s), Some(c)) => FoldResult::Results(alloc::vec![s, c]),
                    _ => FoldResult::Failed,
                }
            }
            MathFold::Isfinite => self.classify(|a| Some(!a.is_nan() && !a.is_inf())),
            MathFold::Isinf => self.classify(|a| Some(a.is_inf())),
            MathFold::Isnan => self.classify(|a| Some(a.is_nan())),
            MathFold::Isnormal => self.classify(ApFloat::is_normal),
            MathFold::Atan2 | MathFold::Powf => {
                let atan2 = kind == MathFold::Atan2;
                self.binary(None, |a, b| {
                    let (a, b) = (a.float()?, b.float()?);
                    if atan2 && a.is_zero() && b.is_zero() {
                        return Some(Scalar::Float(ApFloat::nan(a.kind)));
                    }
                    Some(Scalar::Float(apply2(atan2, a, b)??))
                })
                .map(Folded::Attr)
                .into()
            }
            MathFold::Libm(op) => {
                let exact = exact(op);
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
                    _ => apply(op, a)?,
                })
            }
        }
    }
}
