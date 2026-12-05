//! Folding instructions of constants to a constant (LLVM's `ConstantFold` and
//! `ConstantFolding`), for the scalars: integers up to 128 bits, `float` and `double`.
//!
//! What LLVM would fold to a constant expression (arithmetic on a global's address), to a
//! NaN (whose payload a target may not keep), or on vectors, is left alone: `None`.

use alloc::vec::Vec;

use crate::codegen::{Layout, constant_bytes};
use crate::ir::{
    BinOp, CastOp, ConstExpr, ConstKind, Constant, FPred, FloatKind, Global, IPred, Module, Type, Value,
    sign_extend, truncate,
};

/// Whether `t` is an integer of more than 128 bits, or a vector of them: whose bits are not all
/// here, so that nothing is folded or known of them.
pub(super) fn wide(t: &Type) -> bool {
    t.scalar().int_bits().is_some_and(|w| w > 128)
}

/// Whether `inst` is of or on such integers ([`wide`]).
pub(super) fn wide_inst(f: &crate::ir::Function, inst: &crate::ir::Inst) -> bool {
    wide(&inst.ty) || inst.args.iter().any(|a| wide(&f.value_type(a)))
}

/// An integer constant's width and bits (`zeroinitializer` of an integer too); none of more than
/// 128 bits (whose bits are not all here: nothing is folded of them).
pub fn int(c: &Constant) -> Option<(u32, u128)> {
    match (&c.ty, &c.kind) {
        (Type::Int(w), _) if *w > 128 => None,
        (Type::Int(w), ConstKind::Int(v)) => Some((*w, *v)),
        (Type::Int(w), ConstKind::Zero) => Some((*w, 0)),
        _ => None,
    }
}

/// A `float`'s or `double`'s value.
pub(super) fn float(c: &Constant) -> Option<f64> {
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
        // vectors: element by element, however written
        _ if a.ty == b.ty && vector_of(&a.ty).is_some() => match (elements(a), elements(b)) {
            (Some(x), Some(y)) => x.iter().zip(&y).all(|(p, q)| same(p, q)),
            _ => a == b,
        },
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
        let (x, y) = (elements(a)?, elements(b)?);
        let r = x.iter().zip(&y).map(|(x, y)| bin(op, x, y)).collect::<Option<Vec<_>>>()?;
        return Some(vector(ty.clone(), r));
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
    if let Some((n, _)) = vector_of(&a.ty) {
        let (x, y) = (elements(a)?, elements(b)?);
        let r = x.iter().zip(&y).map(|(x, y)| icmp(pred, x, y)).collect::<Option<Vec<_>>>()?;
        return Some(vector(bools(n), r));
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
    if let Some((n, _)) = vector_of(&a.ty) {
        let (x, y) = (elements(a)?, elements(b)?);
        let r = x.iter().zip(&y).map(|(x, y)| fcmp(pred, x, y)).collect::<Option<Vec<_>>>()?;
        return Some(vector(bools(n), r));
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
    if is_poison(v) {
        return Some(Constant::poison(ty.clone()));
    }
    // of undef: zero where the result is bounded (the top bits of an extension, an integer
    // made a float), else undef
    if is_undef(v) {
        return Some(match op {
            CastOp::ZExt | CastOp::SExt | CastOp::UIToFP | CastOp::SIToFP => match ty {
                Type::Int(w) => Constant::int(*w, 0),
                Type::Float(_) => Constant { ty: ty.clone(), kind: ConstKind::Float(0) },
                t => Constant::zero(t.clone()),
            },
            _ => Constant::undef(ty.clone()),
        });
    }
    if matches!(ty, Type::Vector { .. }) || matches!(v.ty, Type::Vector { .. }) {
        if is_poison(v) {
            return Some(Constant::poison(ty.clone()));
        }
        // element by element, but for a bitcast to elements of another size
        if let (Some((n, _)), Some((m, e))) = (vector_of(&v.ty), vector_of(ty))
            && n == m
            && (op != CastOp::BitCast || element_bits(&v.ty) == element_bits(ty))
        {
            let r = elements(v)?.iter().map(|x| cast(op, x, e)).collect::<Option<Vec<_>>>()?;
            return Some(vector(ty.clone(), r));
        }
        if op != CastOp::BitCast {
            return None;
        }
        return from_bits(ty, to_bits(v)?);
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
            // a half or a bfloat of an integer a double holds exactly: rounded once
            if let Type::Float(k @ (FloatKind::Half | FloatKind::BFloat)) = ty {
                let s = if op == CastOp::SIToFP { sign_extend(x, w) } else { x as i128 };
                if s.unsigned_abs() > 1u128 << 53 {
                    return None;
                }
                return Some(Constant::float(*k, crate::ir::from_f64(*k, s as f64)));
            }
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
    if matches!(v.ty, Type::Vector { .. }) {
        let r = elements(v)?.iter().map(fneg).collect::<Option<Vec<_>>>()?;
        return Some(vector(v.ty.clone(), r));
    }
    make_float(&v.ty, -float(v)?)
}

/// A call of the intrinsic `name` (`llvm.ctpop.i32`, `llvm.sin.f64`, ...) on constants (LLVM's
/// `ConstantFoldCall`): the integer ones, the exact float ones, and with `std` the libm ones.
pub fn call(name: &str, args: &[Constant], ty: &Type) -> Option<Constant> {
    // of a fixed vector, lane by lane (ConstantFoldFixedVectorCall): a vector argument's
    // element, a scalar one as it is
    if let Type::Vector { len, scalable: false, elem } = ty {
        let lanes: Vec<Vec<Constant>> = args.iter().map(|a| if matches!(a.ty, Type::Vector { .. }) { elements(a) } else { Some(alloc::vec![a.clone(); *len as usize]) }).collect::<Option<_>>()?;
        let mut out = Vec::with_capacity(*len as usize);
        for k in 0..*len as usize {
            let lane: Vec<Constant> = lanes.iter().map(|l| l.get(k).cloned()).collect::<Option<_>>()?;
            out.push(call(name, &lane, elem)?);
        }
        return Some(vector(ty.clone(), out));
    }
    let base = name.strip_prefix("llvm.")?.rsplit_once('.')?.0;
    if let Some(c) = int_call(base, args, ty) {
        return Some(c);
    }
    if let Some(c) = exact_float_call(base, args, ty) {
        return Some(c);
    }
    libm_call(base, args, ty)
}

/// The integer intrinsics (`ConstantFoldScalarCall1` / `2` / `3` on `ConstantInt`s).
fn int_call(base: &str, args: &[Constant], ty: &Type) -> Option<Constant> {
    let x: alloc::vec::Vec<(u32, u128)> = args.iter().map(int).collect::<Option<_>>()?;
    let int_ty = |c: u128| match ty {
        Type::Int(w) => Some(Constant::int(*w, truncate(c, *w))),
        _ => None,
    };
    let s = |(w, v): (u32, u128)| sign_extend(v, w);
    let r = match (base, x.as_slice()) {
        ("ctpop", &[(_, a)]) => u128::from(a.count_ones()),
        ("bswap", &[(w, a)]) if w % 16 == 0 => a.swap_bytes() >> (128 - w),
        ("bitreverse", &[(w, a)]) => a.reverse_bits() >> (128 - w),
        ("ctlz" | "cttz", &[(_, 0), (1, 1)]) => return Some(Constant::poison(ty.clone())),
        ("ctlz", &[(w, a), _]) => u128::from(a.leading_zeros() - (128 - w)),
        ("cttz", &[(w, a), _]) => u128::from(core::cmp::min(a.trailing_zeros(), w)),
        ("abs", &[(w, a), (1, p)]) if a == 1u128 << (w - 1) && p == 1 => return Some(Constant::poison(ty.clone())),
        ("abs", &[a, _]) => s(a).unsigned_abs(),
        ("smin", &[a, b]) => if s(a) < s(b) { a.1 } else { b.1 },
        ("smax", &[a, b]) => if s(a) > s(b) { a.1 } else { b.1 },
        ("umin", &[a, b]) => core::cmp::min(a.1, b.1),
        ("umax", &[a, b]) => core::cmp::max(a.1, b.1),
        ("fshl" | "fshr", &[(w, a), (_, b), (_, c)]) => {
            let c = (c % u128::from(w)) as u32;
            let left = if base == "fshl" { c } else { (w - c) % w };
            if left == 0 {
                if base == "fshl" { a } else { b }
            } else {
                (a << left) | (b >> (w - left))
            }
        }
        ("uadd.sat", &[(w, a), (_, b)]) => a.checked_add(b).filter(|r| w == 128 || r >> w == 0).unwrap_or(mask(w)),
        ("usub.sat", &[(_, a), (_, b)]) => a.saturating_sub(b),
        ("sadd.sat" | "ssub.sat", &[a, b]) => {
            let w = a.0;
            let r = if base == "sadd.sat" { s(a).checked_add(s(b)) } else { s(a).checked_sub(s(b)) };
            let lo = if w == 128 { i128::MIN } else { -(1i128 << (w - 1)) };
            let hi = if w == 128 { i128::MAX } else { (1i128 << (w - 1)) - 1 };
            let r = match r {
                Some(r) => r.clamp(lo, hi),
                None => if s(b) > 0 && base == "sadd.sat" || s(b) < 0 && base == "ssub.sat" { hi } else { lo },
            };
            r as u128
        }
        (op, &[a, b]) if op.ends_with(".with.overflow") => {
            let w = a.0;
            let fits_s = |r: i128| w == 128 || sign_extend(truncate(r as u128, w), w) == r;
            let fits_u = |r: u128| w == 128 || r >> w == 0;
            let (r, o) = match op.strip_suffix(".with.overflow")? {
                "sadd" => s(a).checked_add(s(b)).map_or((s(a).wrapping_add(s(b)) as u128, true), |r| (r as u128, !fits_s(r))),
                "ssub" => s(a).checked_sub(s(b)).map_or((s(a).wrapping_sub(s(b)) as u128, true), |r| (r as u128, !fits_s(r))),
                "smul" => s(a).checked_mul(s(b)).map_or((s(a).wrapping_mul(s(b)) as u128, true), |r| (r as u128, !fits_s(r))),
                "uadd" => a.1.checked_add(b.1).map_or((a.1.wrapping_add(b.1), true), |r| (r, !fits_u(r))),
                "usub" => (a.1.wrapping_sub(b.1), a.1 < b.1),
                "umul" => a.1.checked_mul(b.1).map_or((a.1.wrapping_mul(b.1), true), |r| (r, !fits_u(r))),
                _ => return None,
            };
            return Some(Constant { ty: ty.clone(), kind: ConstKind::Aggregate(alloc::vec![Constant::int(w, truncate(r, w)), Constant::bool(o)]) });
        }
        _ => return None,
    };
    int_ty(r)
}

fn mask(w: u32) -> u128 {
    if w >= 128 { u128::MAX } else { (1u128 << w) - 1 }
}

/// The float intrinsics folded exactly (APFloat's `clearSign`, `copySign`, `minnum`,
/// `roundToIntegral`, ...): `float` and `double`.
fn exact_float_call(base: &str, args: &[Constant], ty: &Type) -> Option<Constant> {
    let Type::Float(k @ (FloatKind::Float | FloatKind::Double)) = ty else { return None };
    let bits: alloc::vec::Vec<u128> = args
        .iter()
        .map(|c| match &c.kind {
            ConstKind::Float(b) => Some(*b),
            ConstKind::Zero => Some(0),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let sign = 1u128 << (k.bits() - 1);
    match (base, bits.as_slice()) {
        ("fabs", &[a]) => return Some(Constant::float(*k, a & !sign)),
        ("copysign", &[a, b]) => return Some(Constant::float(*k, (a & !sign) | (b & sign))),
        _ => {}
    }
    let x: alloc::vec::Vec<f64> = args.iter().map(float).collect::<Option<_>>()?;
    // -0 below +0, as APFloat's minnum / maxnum / minimum / maximum have it
    let less = |a: f64, b: f64| a < b || (a == 0.0 && b == 0.0 && a.is_sign_negative() && !b.is_sign_negative());
    let r = match (base, x.as_slice()) {
        ("minnum" | "maxnum", &[a, b]) if a.is_nan() => b,
        ("minnum" | "maxnum", &[a, b]) if b.is_nan() => a,
        ("minnum" | "minimum", &[a, b]) => if less(b, a) { b } else { a },
        ("maxnum" | "maximum", &[a, b]) => if less(a, b) { b } else { a },
        ("floor", &[a]) => round_integral(a, Rounding::Down),
        ("ceil", &[a]) => round_integral(a, Rounding::Up),
        ("trunc", &[a]) => round_integral(a, Rounding::Zero),
        ("round", &[a]) => round_integral(a, Rounding::Away),
        ("roundeven" | "rint" | "nearbyint", &[a]) => round_integral(a, Rounding::Even),
        _ => return None,
    };
    make_float(ty, r)
}

#[derive(Clone, Copy, PartialEq)]
enum Rounding {
    Down,
    Up,
    Zero,
    Away,
    Even,
}

/// `a` rounded to an integer (APFloat's `roundToIntegral`); the sign of a zero kept.
fn round_integral(a: f64, mode: Rounding) -> f64 {
    if !a.is_finite() || a.abs() >= 4_503_599_627_370_496.0 {
        return a;
    }
    let t = a as i64 as f64;
    let diff = a - t;
    let step = if a < 0.0 { -1.0 } else { 1.0 };
    let r = match mode {
        Rounding::Zero => t,
        Rounding::Down => if diff < 0.0 { t - 1.0 } else { t },
        Rounding::Up => if diff > 0.0 { t + 1.0 } else { t },
        Rounding::Away => if diff.abs() >= 0.5 { t + step } else { t },
        Rounding::Even => {
            if diff.abs() > 0.5 || (diff.abs() == 0.5 && (t as i64) % 2 != 0) { t + step } else { t }
        }
    };
    if r == 0.0 { if a.is_sign_negative() { -0.0 } else { 0.0 } } else { r }
}

/// The libm intrinsics (`ConstantFoldFP`): the host's libm in double precision, rounded to the
/// call's type; `float` and `double` only, and not when libm would raise an exception other
/// than inexact (a NaN, an overflow, an underflow); `fma` / `fmuladd` fused.
#[cfg(feature = "std")]
fn libm_call(base: &str, args: &[Constant], ty: &Type) -> Option<Constant> {
    let x: alloc::vec::Vec<f64> = args.iter().map(float).collect::<Option<_>>()?;
    if let ("fma" | "fmuladd", &[a, b, c]) = (base, x.as_slice()) {
        return match ty {
            Type::Float(FloatKind::Float) => make_float(ty, f64::from((a as f32).mul_add(b as f32, c as f32))),
            _ => make_float(ty, a.mul_add(b, c)),
        };
    }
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

/// The libm functions folded, of one argument and of two (LLVM's `ConstantFoldLibCall1` /
/// `ConstantFoldLibCall2`): of `double`s, and of `float`s by their names with `f`.
const LIBM_1: &[&str] = &[
    "acos", "asin", "atan", "ceil", "cos", "cosh", "exp", "exp2", "fabs", "floor", "log", "log2", "log10", "nearbyint", "rint", "roundeven", "round", "sin",
    "sinh", "sqrt", "tan", "tanh", "trunc",
];
const LIBM_2: &[&str] = &["pow", "fmod", "atan2"];

/// The libm function `name` of type `fty` names (LLVM's `getLibFunc` with
/// `isValidProtoForLibFunc`): its name of `double`s, and its arity.
fn libm_function<'n>(name: &'n str, fty: &Type) -> Option<(&'n str, usize)> {
    let Type::Function(ft) = fty else { return None };
    let (base, kind) = if LIBM_1.contains(&name) || LIBM_2.contains(&name) {
        (name, FloatKind::Double)
    } else {
        let b = name.strip_suffix('f')?;
        (b, FloatKind::Float)
    };
    let arity = if LIBM_1.contains(&base) {
        1
    } else if LIBM_2.contains(&base) {
        2
    } else {
        return None;
    };
    let t = Type::Float(kind);
    (ft.ret == t && !ft.vararg && ft.params.len() == arity && ft.params.iter().all(|p| *p == t)).then_some((base, arity))
}

/// A call of the libm function `name` of type `fty` on constants (LLVM's `ConstantFoldCall`
/// of a library function): with `std`, by the host's libm in double precision, not when it
/// would raise an exception other than inexact.
#[cfg(feature = "std")]
pub(super) fn lib_call(name: &str, fty: &Type, args: &[Constant]) -> Option<Constant> {
    let (base, _) = libm_function(name, fty)?;
    let ty = &args.first()?.ty;
    let x: Vec<f64> = args.iter().map(float).collect::<Option<_>>()?;
    // of finite arguments only
    if x.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let r = match (base, x.as_slice()) {
        ("acos", &[a]) => libm(a.acos(), &x)?,
        ("asin", &[a]) => libm(a.asin(), &x)?,
        ("atan", &[a]) if a == 0.0 => a,
        ("atan", &[a]) => libm(a.atan(), &x)?,
        ("ceil", &[a]) => a.ceil(),
        ("cos", &[a]) => libm(a.cos(), &x)?,
        ("cosh", &[a]) => libm(a.cosh(), &x)?,
        ("exp", &[a]) => libm(a.exp(), &x)?,
        ("exp2", &[a]) => libm(2f64.powf(a), &x)?,
        ("fabs", &[a]) => a.abs(),
        ("floor", &[a]) => a.floor(),
        ("log" | "log2" | "log10", &[a]) if a <= 0.0 => return None,
        ("log", &[a]) => libm(a.ln(), &x)?,
        ("log2", &[a]) => libm(a.log2(), &x)?,
        ("log10", &[a]) => libm(a.log10(), &x)?,
        ("nearbyint" | "rint" | "roundeven", &[a]) => a.round_ties_even(),
        ("round", &[a]) => a.round(),
        ("sin", &[a]) => libm(a.sin(), &x)?,
        ("sinh", &[a]) => libm(a.sinh(), &x)?,
        ("sqrt", &[a]) if a.is_sign_negative() => return None,
        ("sqrt", &[a]) => libm(a.sqrt(), &x)?,
        ("tan", &[a]) => libm(a.tan(), &x)?,
        ("tanh", &[a]) => libm(a.tanh(), &x)?,
        ("trunc", &[a]) => a.trunc(),
        ("pow", &[a, b]) => libm(a.powf(b), &x)?,
        // `APFloat::mod`: exact, of a nonzero divisor
        ("fmod", &[a, b]) if b != 0.0 => a % b,
        ("atan2", &[a, b]) if a == 0.0 && b == 0.0 => return None,
        ("atan2", &[a, b]) => libm(a.atan2(b), &x)?,
        _ => return None,
    };
    make_float(ty, r)
}

#[cfg(not(feature = "std"))]
pub(super) fn lib_call(_: &str, _: &Type, _: &[Constant]) -> Option<Constant> {
    None
}

/// Whether a call of the libm function `name` of type `fty` on `args` is sure not to fail
/// (set `errno`), so it may go when unused (LLVM's `isMathLibCallNoop`).
pub(super) fn lib_call_noop(name: &str, fty: &Type, args: &[Value]) -> bool {
    let Some((base, _)) = libm_function(name, fty) else { return false };
    let x: Option<Vec<(f64, bool)>> = args.iter().map(|a| a.as_const().and_then(|c| Some((float(c)?, c.ty == Type::Float(FloatKind::Double))))).collect();
    let Some(x) = x else { return false };
    let double = x.first().is_some_and(|v| v.1);
    let range = |a: f64, d: (f64, f64), f: (f64, f64)| {
        let (lo, hi) = if double { d } else { f };
        !(a < lo || a > hi)
    };
    match (base, x.as_slice()) {
        ("log" | "log2" | "log10", &[(a, _)]) => a.is_nan() || (a != 0.0 && !a.is_sign_negative()),
        ("exp", &[(a, _)]) => range(a, (-745.0, 709.0), (-103.0, 88.0)),
        ("exp2", &[(a, _)]) => range(a, (-1074.0, 1023.0), (-149.0, 127.0)),
        ("sin" | "cos", &[(a, _)]) => !a.is_infinite(),
        ("tan", &[_]) => lib_call(name, fty, &args.iter().filter_map(|a| a.as_const().cloned()).collect::<Vec<_>>()).is_some(),
        ("atan", &[_]) => true,
        ("asin" | "acos", &[(a, _)]) => !(a < -1.0 || a > 1.0),
        ("sinh" | "cosh", &[(a, _)]) => range(a, (-710.0, 710.0), (-89.0, 89.0)),
        ("sqrt", &[(a, _)]) => a.is_nan() || a == 0.0 || !a.is_sign_negative(),
        ("pow", &[_, _]) => lib_call(name, fty, &args.iter().filter_map(|a| a.as_const().cloned()).collect::<Vec<_>>()).is_some(),
        ("fmod", &[(a, _), (b, _)]) => a.is_nan() || b.is_nan() || (!a.is_infinite() && b != 0.0),
        ("atan2", &[(a, _), (b, _)]) => a != 0.0 || b != 0.0,
        _ => false,
    }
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
fn libm_call(_: &str, _: &[Constant], _: &Type) -> Option<Constant> {
    None
}

/// What a load of a `ty` from `p` reads, `p` a constant global (at a constant offset) that is
/// definitive (LLVM's `ConstantFoldLoadFromConstPtr`).
pub(super) fn load(module: &Module, layout: &Layout, p: &Constant, ty: &Type) -> Option<Constant> {
    let (g, off) = constant_global(module, layout, p)?;
    let init = g.init.as_ref()?;
    // the element there of the type read (`getConstantAtOffset`, `ConstantFoldLoadThroughBitcast`)
    if let Some(c) = constant_at(init, layout, off, ty) {
        return Some(c);
    }
    let ty = ty.clone();
    let n = layout.store_size(&ty).ok()?;
    let bytes = constant_bytes(init, layout, off, n)?;
    let mut v = 0u128;
    for (k, b) in bytes.iter().enumerate().take(16) {
        v |= u128::from(*b) << (8 * k);
    }
    match ty {
        Type::Int(w) if w <= 128 => Some(Constant::int(w, truncate(v, w))),
        Type::Float(k @ (FloatKind::Float | FloatKind::Double)) => Some(Constant::float(k, v)),
        Type::Ptr(a) if v == 0 => Some(Constant::null(a)),
        _ => None,
    }
}

/// The part of constant `c` at byte `off` that is of type `ty`: an element starting there, or at
/// 0 its first element, and so on down (LLVM's `getConstantAtOffset` and
/// `ConstantFoldLoadThroughBitcast` of the same type).
fn constant_at(c: &Constant, layout: &Layout, off: u64, ty: &Type) -> Option<Constant> {
    let ConstKind::Aggregate(elems) = &c.kind else {
        return (off == 0 && c.ty == *ty).then(|| c.clone());
    };
    if off == 0 && c.ty == *ty {
        return Some(c.clone());
    }
    for (k, e) in elems.iter().enumerate().rev() {
        let start = u64::try_from(layout.offset(&c.ty, &[0, k as i64]).ok()?.0).ok()?;
        if start <= off {
            return (off - start < layout.size(&e.ty).ok()?).then(|| constant_at(e, layout, off - start, ty)).flatten();
        }
    }
    None
}

/// The constant global `p` points into, its initializer the one at run time, and the offset
/// (LLVM's `isConstant` and `hasDefinitiveInitializer`, through constant `getelementptr`s).
fn constant_global<'m>(
    module: &'m Module,
    layout: &Layout,
    p: &Constant,
) -> Option<(&'m Global, u64)> {
    let mut c = p.clone();
    let mut off: i64 = 0;
    let name = loop {
        match c.kind {
            ConstKind::Global(name) => break name,
            ConstKind::Expr(e) => match *e {
                ConstExpr::Gep {
                    elem,
                    base,
                    indices,
                    ..
                } => {
                    let idx: Vec<i64> = indices
                        .iter()
                        .map(|x| x.as_signed().map(|v| v as i64))
                        .collect::<Option<_>>()?;
                    off += layout.offset(&elem, &idx).ok()?.0;
                    c = base;
                }
                _ => return None,
            },
            _ => return None,
        }
    };
    let g = module.globals.iter().find(|g| g.name == name)?;
    let definitive = matches!(
        g.linkage.as_deref(),
        None | Some("private" | "internal" | "linkonce_odr" | "weak_odr")
    );
    if !g.constant || !definitive {
        return None;
    }
    g.init.as_ref()?;
    Some((g, u64::try_from(off).ok()?))
}

/// The string `p` points at, up to its NUL (LLVM's `getConstantStringInfo` of a NUL-terminated
/// one: in an `[n x i8]` constant).
pub(super) fn string(module: &Module, layout: &Layout, p: &Constant) -> Option<Vec<u8>> {
    let (g, off) = constant_global(module, layout, p)?;
    let Type::Array(n, e) = &g.ty else {
        return None;
    };
    if **e != Type::Int(8) || off >= *n {
        return None;
    }
    let bytes = constant_bytes(g.init.as_ref()?, layout, off, n - off)?;
    let end = bytes.iter().position(|&b| b == 0)?;
    Some(bytes[..end].to_vec())
}

/// A fixed vector's length and element type.
fn vector_of(ty: &Type) -> Option<(u32, &Type)> {
    match ty {
        Type::Vector {
            len,
            scalable: false,
            elem,
        } => Some((*len, elem)),
        _ => None,
    }
}

/// `<n x i1>`.
fn bools(n: u32) -> Type {
    Type::Vector {
        len: n,
        scalable: false,
        elem: alloc::boxed::Box::new(Type::I1),
    }
}

/// The bits of a vector's element.
fn element_bits(ty: &Type) -> Option<u32> {
    match vector_of(ty)?.1 {
        Type::Int(w) => Some(*w),
        Type::Float(k) => Some(k.bits()),
        _ => None,
    }
}

/// A fixed vector constant's elements (LLVM's `getAggregateElement`).
pub fn elements(c: &Constant) -> Option<Vec<Constant>> {
    let (n, e) = vector_of(&c.ty)?;
    let n = n as usize;
    Some(match &c.kind {
        ConstKind::Aggregate(v) => v.clone(),
        ConstKind::Splat(x) => alloc::vec![(**x).clone(); n],
        ConstKind::Zero => alloc::vec![
            match e {
                Type::Int(w) => Constant::int(*w, 0),
                t => Constant::zero(t.clone()),
            };
            n
        ],
        ConstKind::Poison => alloc::vec![Constant::poison(e.clone()); n],
        ConstKind::Undef => alloc::vec![Constant::undef(e.clone()); n],
        _ => return None,
    })
}

/// Whether a scalar constant is its type's zero (LLVM's `isNullValue`).
fn null_value(c: &Constant) -> bool {
    match &c.kind {
        ConstKind::Zero | ConstKind::Null => true,
        ConstKind::Int(v) | ConstKind::Float(v) => *v == 0,
        _ => false,
    }
}

/// The vector of `elems` (LLVM's `ConstantVector::get`): `zeroinitializer`, `poison` or
/// `undef` when every element is that.
pub fn vector(ty: Type, elems: Vec<Constant>) -> Constant {
    let first = &elems[0];
    let all_same = elems.iter().all(|x| x == first);
    if all_same && null_value(first) {
        return Constant::zero(ty);
    }
    if all_same && is_poison(first) {
        return Constant::poison(ty);
    }
    if all_same && matches!(first.kind, ConstKind::Undef) {
        return Constant::undef(ty);
    }
    // of one integer or float: a splat (LLVM's `ConstantDataVector::getSplat`)
    if all_same && matches!(first.kind, ConstKind::Int(_) | ConstKind::Float(_)) {
        let first = first.clone();
        return Constant { ty, kind: ConstKind::Splat(alloc::boxed::Box::new(first)) };
    }
    Constant {
        ty,
        kind: ConstKind::Aggregate(elems),
    }
}

/// A vector's element `k`: poison past its end.
pub fn extract_element(v: &Constant, k: u128) -> Option<Constant> {
    let (n, e) = vector_of(&v.ty)?;
    if k >= u128::from(n) {
        return Some(Constant::poison(e.clone()));
    }
    elements(v)?.into_iter().nth(k as usize)
}

/// A vector with element `k` `x`: poison past its end.
pub fn insert_element(v: &Constant, x: &Constant, k: u128) -> Option<Constant> {
    let (n, _) = vector_of(&v.ty)?;
    if k >= u128::from(n) {
        return Some(Constant::poison(v.ty.clone()));
    }
    let mut elems = elements(v)?;
    elems[k as usize] = x.clone();
    Some(vector(v.ty.clone(), elems))
}

/// A constant's bits, the first element lowest (little-endian), up to 128 of them.
fn to_bits(c: &Constant) -> Option<u128> {
    match (&c.ty, &c.kind) {
        (Type::Vector { .. }, _) => {
            let w = element_bits(&c.ty)?;
            let (n, _) = vector_of(&c.ty)?;
            if u64::from(w) * u64::from(n) > 128 {
                return None;
            }
            let mut bits = 0u128;
            for (k, x) in elements(c)?.iter().enumerate() {
                bits |= to_bits(x)? << (k as u32 * w);
            }
            Some(bits)
        }
        (Type::Int(_), _) => int(c).map(|x| x.1),
        (Type::Float(_), ConstKind::Float(b)) => Some(*b),
        (Type::Float(_), ConstKind::Zero) => Some(0),
        _ => None,
    }
}

/// The constant of `ty` of these bits; `None` for a NaN (whose payload a target may not keep).
fn from_bits(ty: &Type, bits: u128) -> Option<Constant> {
    match ty {
        Type::Vector { .. } => {
            let w = element_bits(ty)?;
            let (n, e) = vector_of(ty)?;
            if u64::from(w) * u64::from(n) > 128 {
                return None;
            }
            let elems = (0..n).map(|k| from_bits(e, truncate(bits >> (k * w), w))).collect::<Option<Vec<_>>>()?;
            Some(vector(ty.clone(), elems))
        }
        Type::Int(w) => Some(Constant::int(*w, truncate(bits, *w))),
        Type::Float(k @ (FloatKind::Float | FloatKind::Double)) => {
            let c = Constant::float(*k, bits);
            if float(&c)?.is_nan() { None } else { Some(c) }
        }
        _ => None,
    }
}
