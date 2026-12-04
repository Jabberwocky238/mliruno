//! Folding instructions of constants to a constant (LLVM's `ConstantFold` and
//! `ConstantFolding`), for the scalars: integers up to 128 bits, `float` and `double`.
//!
//! What LLVM would fold to a constant expression (arithmetic on a global's address), to a
//! NaN (whose payload a target may not keep), or on vectors, is left alone: `None`.

use crate::ir::{
    BinOp, CastOp, ConstKind, Constant, FPred, FloatKind, IPred, Type, sign_extend, truncate,
};

/// An integer constant's width and bits (`zeroinitializer` of an integer too).
pub fn int(c: &Constant) -> Option<(u32, u128)> {
    match (&c.ty, &c.kind) {
        (Type::Int(w), ConstKind::Int(v)) => Some((*w, *v)),
        (Type::Int(w), ConstKind::Zero) => Some((*w, 0)),
        _ => None,
    }
}

/// A `float`'s or `double`'s value.
fn float(c: &Constant) -> Option<f64> {
    let bits = match &c.kind {
        ConstKind::Float(b) => *b,
        ConstKind::Zero => 0,
        _ => return None,
    };
    match c.ty {
        Type::Float(FloatKind::Double) => Some(f64::from_bits(bits as u64)),
        Type::Float(FloatKind::Float) => Some(f64::from(f32::from_bits(bits as u32))),
        _ => None,
    }
}

/// A `float` or `double` of `ty` that is `v` (`v` already of `float`'s precision for one):
/// `None` for a NaN.
pub(super) fn make_float(ty: &Type, v: f64) -> Option<Constant> {
    if v.is_nan() {
        return None;
    }
    match ty {
        Type::Float(FloatKind::Double) => Some(Constant::f64(v)),
        Type::Float(FloatKind::Float) => Some(Constant::f32(v as f32)),
        _ => None,
    }
}

pub fn is_poison(c: &Constant) -> bool {
    matches!(c.kind, ConstKind::Poison)
}

/// `undef` (not `poison`).
pub fn is_undef(c: &Constant) -> bool {
    matches!(c.kind, ConstKind::Undef)
}

fn all_ones(w: u32) -> u128 {
    truncate(u128::MAX, w)
}

/// The constant of `ty` that is `op`'s identity: `x op id` is `x` (and `id op x`, but for the
/// operations `rhs_only`).
fn identity(op: BinOp, ty: &Type) -> Option<(Constant, bool)> {
    let w = ty.int_bits();
    let f = |v: f64| make_float(ty, v);
    Some(match op {
        BinOp::Add | BinOp::Or | BinOp::Xor => (Constant::int(w?, 0), false),
        BinOp::Sub | BinOp::Shl | BinOp::LShr | BinOp::AShr => (Constant::int(w?, 0), true),
        BinOp::Mul => (Constant::int(w?, 1), false),
        BinOp::UDiv | BinOp::SDiv => (Constant::int(w?, 1), true),
        BinOp::And => (Constant::int(w?, all_ones(w?)), false),
        BinOp::FAdd => (f(-0.0)?, false),
        BinOp::FSub => (f(0.0)?, true),
        BinOp::FMul => (f(1.0)?, false),
        BinOp::FDiv => (f(1.0)?, true),
        _ => return None,
    })
}

/// Whether two constants are the same value (an integer's `zeroinitializer` is its 0).
pub fn same(a: &Constant, b: &Constant) -> bool {
    match (int(a), int(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// `a op b` (LLVM's `ConstantFoldBinaryInstruction`; flags do not matter to it).
pub fn bin(op: BinOp, a: &Constant, b: &Constant) -> Option<Constant> {
    if let Some((id, rhs_only)) = identity(op, &a.ty) {
        if !rhs_only && same(a, &id) {
            return Some(b.clone());
        }
        if same(b, &id) {
            return Some(a.clone());
        }
    }
    let ty = &a.ty;
    if is_poison(a) || is_poison(b) {
        return Some(Constant::poison(ty.clone()));
    }
    if matches!(ty, Type::Vector { .. }) {
        return None;
    }
    if is_undef(a) || is_undef(b) {
        let both = is_undef(a) && is_undef(b);
        let zero = || ty.int_bits().map(|w| Constant::int(w, 0));
        return match op {
            BinOp::Xor if both => zero(),
            BinOp::Xor | BinOp::Add | BinOp::Sub => Some(Constant::undef(ty.clone())),
            BinOp::And | BinOp::Mul | BinOp::Or if both => Some(a.clone()),
            BinOp::And => zero(),
            BinOp::Mul => {
                let odd = [a, b]
                    .iter()
                    .any(|c| int(c).is_some_and(|(_, v)| v & 1 == 1));
                if odd {
                    Some(Constant::undef(ty.clone()))
                } else {
                    zero()
                }
            }
            BinOp::Or => ty.int_bits().map(|w| Constant::int(w, all_ones(w))),
            BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem => {
                if is_undef(b) || int(b).is_some_and(|(_, v)| v == 0) {
                    Some(Constant::poison(ty.clone()))
                } else {
                    zero()
                }
            }
            BinOp::Shl | BinOp::LShr | BinOp::AShr => {
                if is_undef(b) {
                    Some(Constant::poison(ty.clone()))
                } else {
                    zero()
                }
            }
            BinOp::FSub if float(a).is_some_and(|v| v == 0.0 && v.is_sign_negative()) => {
                Some(b.clone())
            }
            BinOp::FSub | BinOp::FAdd | BinOp::FMul | BinOp::FDiv | BinOp::FRem if both => {
                Some(a.clone())
            }
            // NaN
            _ => None,
        };
    }
    if let (Some((w, x)), Some((_, y))) = (int(a), int(b)) {
        let (sx, sy) = (sign_extend(x, w), sign_extend(y, w));
        let min = 1u128 << (w - 1);
        let poison = || Some(Constant::poison(ty.clone()));
        let v = match op {
            BinOp::Add => x.wrapping_add(y),
            BinOp::Sub => x.wrapping_sub(y),
            BinOp::Mul => x.wrapping_mul(y),
            BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem if y == 0 => return poison(),
            BinOp::UDiv => x / y,
            BinOp::URem => x % y,
            BinOp::SDiv | BinOp::SRem if x == min && y == all_ones(w) => return poison(),
            BinOp::SDiv => sx.wrapping_div(sy) as u128,
            BinOp::SRem => sx.wrapping_rem(sy) as u128,
            BinOp::And => x & y,
            BinOp::Or => x | y,
            BinOp::Xor => x ^ y,
            BinOp::Shl | BinOp::LShr | BinOp::AShr if y >= u128::from(w) => return poison(),
            BinOp::Shl => x << y,
            BinOp::LShr => x >> y,
            BinOp::AShr => (sx >> y) as u128,
            _ => return None,
        };
        return Some(Constant::int(w, v));
    }
    if let (Some(x), Some(y)) = (float(a), float(b)) {
        let single = matches!(ty, Type::Float(FloatKind::Float));
        let v = if single {
            let (x, y) = (x as f32, y as f32);
            f64::from(match op {
                BinOp::FAdd => x + y,
                BinOp::FSub => x - y,
                BinOp::FMul => x * y,
                BinOp::FDiv => x / y,
                BinOp::FRem => x % y,
                _ => return None,
            })
        } else {
            match op {
                BinOp::FAdd => x + y,
                BinOp::FSub => x - y,
                BinOp::FMul => x * y,
                BinOp::FDiv => x / y,
                BinOp::FRem => x % y,
                _ => return None,
            }
        };
        return make_float(ty, v);
    }
    None
}

/// Whether `pred` holds of two integers of width `w`.
pub fn icmp_holds(pred: IPred, w: u32, x: u128, y: u128) -> bool {
    let (sx, sy) = (sign_extend(x, w), sign_extend(y, w));
    match pred {
        IPred::Eq => x == y,
        IPred::Ne => x != y,
        IPred::Ugt => x > y,
        IPred::Uge => x >= y,
        IPred::Ult => x < y,
        IPred::Ule => x <= y,
        IPred::Sgt => sx > sy,
        IPred::Sge => sx >= sy,
        IPred::Slt => sx < sy,
        IPred::Sle => sx <= sy,
    }
}

/// Whether `pred` is true of equal operands.
pub fn true_when_equal(pred: IPred) -> bool {
    matches!(
        pred,
        IPred::Eq | IPred::Uge | IPred::Ule | IPred::Sge | IPred::Sle
    )
}

/// `icmp pred a, b`.
pub fn icmp(pred: IPred, a: &Constant, b: &Constant) -> Option<Constant> {
    if matches!(a.ty, Type::Vector { .. }) {
        return None;
    }
    if is_poison(a) || is_poison(b) {
        return Some(Constant::poison(Type::I1));
    }
    if let (Some((w, x)), Some((_, y))) = (int(a), int(b)) {
        return Some(Constant::bool(icmp_holds(pred, w, x, y)));
    }
    let null = |c: &Constant| matches!(c.kind, ConstKind::Null | ConstKind::Zero) && c.ty.is_ptr();
    if null(a) && null(b) {
        return Some(Constant::bool(true_when_equal(pred)));
    }
    None
}

/// `fcmp pred a, b`.
pub fn fcmp(pred: FPred, a: &Constant, b: &Constant) -> Option<Constant> {
    if matches!(a.ty, Type::Vector { .. }) {
        return None;
    }
    if is_poison(a) || is_poison(b) {
        return Some(Constant::poison(Type::I1));
    }
    let (x, y) = (float(a)?, float(b)?);
    let uno = x.is_nan() || y.is_nan();
    let r = match pred {
        FPred::False => false,
        FPred::True => true,
        FPred::Ord => !uno,
        FPred::Uno => uno,
        FPred::Oeq => x == y,
        FPred::Ogt => x > y,
        FPred::Oge => x >= y,
        FPred::Olt => x < y,
        FPred::Ole => x <= y,
        FPred::One => !uno && x != y,
        FPred::Ueq => uno || x == y,
        FPred::Ugt => uno || x > y,
        FPred::Uge => uno || x >= y,
        FPred::Ult => uno || x < y,
        FPred::Ule => uno || x <= y,
        FPred::Une => x != y,
    };
    Some(Constant::bool(r))
}

/// `op v to ty`.
pub fn cast(op: CastOp, v: &Constant, ty: &Type) -> Option<Constant> {
    if matches!(ty, Type::Vector { .. }) || matches!(v.ty, Type::Vector { .. }) {
        return None;
    }
    if is_poison(v) {
        return Some(Constant::poison(ty.clone()));
    }
    if is_undef(v) {
        return None;
    }
    let poison = || Some(Constant::poison(ty.clone()));
    match op {
        CastOp::Trunc | CastOp::ZExt | CastOp::SExt => {
            let (w, x) = int(v)?;
            let to = ty.int_bits()?;
            Some(Constant::int(
                to,
                if op == CastOp::SExt {
                    sign_extend(x, w) as u128
                } else {
                    x
                },
            ))
        }
        CastOp::UIToFP | CastOp::SIToFP => {
            let (w, x) = int(v)?;
            let single = matches!(ty, Type::Float(FloatKind::Float));
            let r = match (op == CastOp::SIToFP, single) {
                (true, true) => f64::from(sign_extend(x, w) as f32),
                (true, false) => sign_extend(x, w) as f64,
                (false, true) => f64::from(x as f32),
                (false, false) => x as f64,
            };
            make_float(ty, r)
        }
        CastOp::FPToUI | CastOp::FPToSI => {
            let x = float(v)?;
            let to = ty.int_bits()?;
            if x.is_nan() || to > 64 {
                return if x.is_nan() { poison() } else { None };
            }
            // toward zero (a value of 2^63 or more is a whole number already)
            let big = (1u128 << 63) as f64;
            let t = if x >= big || x <= -big {
                x
            } else {
                x as i64 as f64
            };
            let fits = if op == CastOp::FPToSI {
                let lim = (1u128 << (to.max(1) - 1)) as f64;
                t >= -lim && t < lim
            } else {
                t > -1.0 && t < (1u128 << to) as f64
            };
            if !fits {
                return poison();
            }
            Some(Constant::int(
                to,
                if op == CastOp::FPToSI {
                    t as i64 as u128
                } else {
                    t as u64 as u128
                },
            ))
        }
        CastOp::FPExt | CastOp::FPTrunc => {
            let x = float(v)?;
            make_float(ty, x)
        }
        CastOp::BitCast => {
            if v.ty == *ty {
                return Some(v.clone());
            }
            match (&v.ty, ty, &v.kind) {
                (Type::Int(w), Type::Float(k), _)
                    if k.bits() == *w && matches!(k, FloatKind::Float | FloatKind::Double) =>
                {
                    let (_, x) = int(v)?;
                    let c = Constant::float(*k, x);
                    if float(&c)?.is_nan() { None } else { Some(c) }
                }
                (Type::Float(k), Type::Int(w), ConstKind::Float(bits)) if k.bits() == *w => {
                    Some(Constant::int(*w, *bits))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// `select c, t, f`.
pub fn select(c: &Constant, t: &Constant, f: &Constant) -> Option<Constant> {
    if is_poison(c) {
        return Some(Constant::poison(t.ty.clone()));
    }
    if let Some((_, v)) = int(c) {
        return Some(if v == 1 { t.clone() } else { f.clone() });
    }
    if t == f {
        return Some(t.clone());
    }
    if is_poison(t) {
        return Some(f.clone());
    }
    if is_poison(f) {
        return Some(t.clone());
    }
    None
}

/// `fneg v`.
pub fn fneg(v: &Constant) -> Option<Constant> {
    if is_poison(v) {
        return Some(v.clone());
    }
    make_float(&v.ty, -float(v)?)
}

/// A call of the libm intrinsic `name` (`llvm.sin.f64`, ...) on constants (LLVM's
/// `ConstantFoldScalarCall1` / `2` with `ConstantFoldFP`): the host's libm in double precision,
/// rounded to the call's type; `float` and `double` only, and not when libm would raise an
/// exception other than inexact (a NaN, an overflow, an underflow).
#[cfg(feature = "std")]
pub fn call(name: &str, args: &[Constant], ty: &Type) -> Option<Constant> {
    let base = name.strip_prefix("llvm.")?.rsplit_once('.')?.0;
    let x: alloc::vec::Vec<f64> = args.iter().map(float).collect::<Option<_>>()?;
    if x.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let r = match (base, x.as_slice()) {
        ("log" | "log2" | "log10", &[0.0]) => f64::NEG_INFINITY,
        ("log" | "log2" | "log10", &[a]) if a < 0.0 => return nan(ty),
        ("log" | "log2" | "log10", &[1.0]) => 0.0,
        ("log", &[a]) => libm(a.ln(), &x)?,
        ("log2", &[a]) => libm(a.log2(), &x)?,
        ("log10", &[a]) => libm(a.log10(), &x)?,
        ("exp", &[a]) => libm(a.exp(), &x)?,
        ("exp2", &[a]) => libm(2f64.powf(a), &x)?,
        ("exp10", &[a]) => libm(10f64.powf(a), &x)?,
        ("sin", &[a]) => libm(a.sin(), &x)?,
        ("cos", &[a]) => libm(a.cos(), &x)?,
        ("sinh", &[a]) => libm(a.sinh(), &x)?,
        ("cosh", &[a]) => libm(a.cosh(), &x)?,
        ("atan", &[a]) if a == 0.0 => a,
        ("atan", &[a]) => libm(a.atan(), &x)?,
        ("sqrt", &[a]) => libm(a.sqrt(), &x)?,
        // a power of two to an integer power is exact: no underflow when subnormal
        ("pow", &[a, b]) if a > 0.0 && a.to_bits() & ((1 << 52) - 1) == 0 && b.fract() == 0.0 && a.powf(b).is_subnormal() => a.powf(b),
        ("pow", &[a, b]) => libm(a.powf(b), &x)?,
        _ => return None,
    };
    make_float(ty, r)
}

/// The default quiet NaN of `ty` (LLVM's `ConstantFP::getNaN`).
#[cfg(feature = "std")]
fn nan(ty: &Type) -> Option<Constant> {
    match ty {
        Type::Float(FloatKind::Double) => Some(Constant::float(FloatKind::Double, 0x7ff8_0000_0000_0000)),
        Type::Float(FloatKind::Float) => Some(Constant::float(FloatKind::Float, 0x7fc0_0000)),
        _ => None,
    }
}

/// A libm result `r` of the finite `args`, unless it raised an exception: invalid (a NaN),
/// overflow or division by zero (an infinity), underflow (a subnormal, or a zero of nonzero
/// arguments).
#[cfg(feature = "std")]
fn libm(r: f64, args: &[f64]) -> Option<f64> {
    let underflow = r.is_subnormal() || (r == 0.0 && args.iter().all(|&a| a != 0.0));
    (r.is_finite() && !underflow).then_some(r)
}

#[cfg(not(feature = "std"))]
pub fn call(_: &str, _: &[Constant], _: &Type) -> Option<Constant> {
    None
}
