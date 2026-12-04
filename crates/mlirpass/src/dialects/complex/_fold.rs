//! The folds of complex's ops (upstream `ComplexOps.cpp`) and what its patterns share: the parts of
//! a complex constant, ops that undo each other, adds and subtracts of zero, multiplies and
//! divides by one

use alloc::vec;
use mlircontext::{ApFloat, Attribute, Contains, FloatKind, OpId, Registry, Type, ValueId, SSA};
use mlirformat::complex;

use crate::dialects::arith::Fmf;
use crate::rewrite::{FoldResult, Folded, Operands};

/// What complex's folds ask of a registry: the ops they look for among the definitions of operands
pub(super) trait ComplexRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<complex::ConstantOp<'a>>
    + Contains<complex::ReOp<'a>>
    + Contains<complex::ImOp<'a>>
    + Contains<complex::CreateOp<'a>>
    + Contains<complex::AddOp<'a>>
    + Contains<complex::SubOp<'a>>
    + Contains<complex::NegOp<'a>>
    + Contains<complex::LogOp<'a>>
    + Contains<complex::ExpOp<'a>>
    + Contains<complex::ConjOp<'a>>
{
}

impl<'a, O> ComplexRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<complex::ConstantOp<'a>>
        + Contains<complex::ReOp<'a>>
        + Contains<complex::ImOp<'a>>
        + Contains<complex::CreateOp<'a>>
        + Contains<complex::AddOp<'a>>
        + Contains<complex::SubOp<'a>>
        + Contains<complex::NegOp<'a>>
        + Contains<complex::LogOp<'a>>
        + Contains<complex::ExpOp<'a>>
        + Contains<complex::ConjOp<'a>>
{
}

pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The ops with a fold
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Constant,
    Bitcast,
    Create,
    Re,
    Im,
    Add,
    Sub,
    Neg,
    Log,
    Exp,
    Conj,
    Mul,
    Div,
}

/// One part of a complex constant: its value, or its literal when the float kind has no value here
#[derive(Clone, Copy)]
enum Part<'s> {
    Value(ApFloat),
    Literal(&'s str),
}

impl Part<'_> {
    fn decimal(lit: &str) -> Option<(alloc::string::String, i64)> {
        let lit = lit.trim_start_matches(['-', '+']);
        if lit.starts_with("0x") {
            return None;
        }
        let (mant, exp) = lit.split_once(['e', 'E']).unwrap_or((lit, "0"));
        let exp: i64 = exp.parse().ok()?;
        let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
        let digits: alloc::string::String = int.chars().chain(frac.chars()).collect();
        digits.chars().all(|c| c.is_ascii_digit()).then_some(())?;
        Some((digits, exp - frac.len() as i64))
    }

    fn is_zero(self) -> bool {
        match self {
            Part::Value(f) => f.is_zero(),
            Part::Literal(l) => Self::decimal(l).is_some_and(|(d, _)| d.chars().all(|c| c == '0')),
        }
    }

    fn is_one(self) -> bool {
        match self {
            Part::Value(f) => f.to_f64() == 1.0,
            Part::Literal(l) => {
                if l.starts_with('-') {
                    return false;
                }
                let Some((d, exp)) = Self::decimal(l) else { return false };
                let d = d.trim_start_matches('0');
                let trailing = d.len() - d.trim_end_matches('0').len();
                d.trim_end_matches('0') == "1" && exp + trailing as i64 == 0
            }
        }
    }

    fn is_nan(self) -> bool {
        match self {
            Part::Value(f) => f.is_nan(),
            Part::Literal(l) => l.contains("nan"),
        }
    }
}

fn parts<'s>(a: Option<&'s Attribute<'_>>) -> Option<[Part<'s>; 2]> {
    let Some(Attribute::Array(xs)) = a else { return None };
    let [re, im] = &xs[..] else { return None };
    let part = |x: &'s Attribute<'_>| -> Option<Part<'s>> {
        let (Attribute::Float { lit, ty } | Attribute::Int { lit, ty: ty @ Some(Type::Float(_)) }) = x else { return None };
        let kind = match ty {
            None => FloatKind::F64,
            Some(Type::Float(k)) => *k,
            Some(_) => return None,
        };
        Some(if ApFloat::supported(kind) { Part::Value(ApFloat::parse(kind, lit)?) } else { Part::Literal(lit) })
    };
    Some([part(re)?, part(im)?])
}

fn constant_value<'a, O: ComplexRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    def_of::<O, complex::ConstantOp<'a>>(ssa, v).and_then(|c| ssa.get::<complex::ConstantOp<'a>>(c)).map(|c| c.value.clone())
}

pub(super) fn fold<'a, O: ComplexRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, c: Operands<'_, 'a>, k: Kind) -> FoldResult<'a> {
    let value = |v: ValueId| Folded::Value(v).into();
    let x = |i: usize| ssa.operand(op, i);
    match k {
        Kind::Constant => ssa.get::<complex::ConstantOp<'a>>(op).map_or(FoldResult::Failed, |o| Folded::Attr(o.value.clone()).into()),
        Kind::Bitcast if ssa.value_type(x(0)) == ssa.value_type(ssa.result(op, 0)) => value(x(0)),
        Kind::Bitcast => FoldResult::Failed,
        Kind::Create => match (def_of::<O, complex::ReOp<'a>>(ssa, x(0)), def_of::<O, complex::ImOp<'a>>(ssa, x(1))) {
            (Some(re), Some(im)) if ssa.operand(re, 0) == ssa.operand(im, 0) => value(ssa.operand(re, 0)),
            _ => FoldResult::Failed,
        },
        Kind::Re | Kind::Im => {
            let i = usize::from(matches!(k, Kind::Im));
            if let Some(Attribute::Array(xs)) = &c[0]
                && xs.len() == 2
            {
                return Folded::Attr(xs[i].clone()).into();
            }
            def_of::<O, complex::CreateOp<'a>>(ssa, x(0)).map_or(FoldResult::Failed, |cr| value(ssa.operand(cr, i)))
        }
        Kind::Add => {
            let (l, r) = (x(0), x(1));
            if let Some(s) = def_of::<O, complex::SubOp<'a>>(ssa, l)
                && r == ssa.operand(s, 1)
            {
                return value(ssa.operand(s, 0));
            }
            if let Some(s) = def_of::<O, complex::SubOp<'a>>(ssa, r)
                && l == ssa.operand(s, 1)
            {
                return value(ssa.operand(s, 0));
            }
            if parts(constant_value(ssa, r).as_ref()).is_some_and(|p| p.iter().all(|f| f.is_zero())) {
                return value(l);
            }
            FoldResult::Failed
        }
        Kind::Sub => {
            let (l, r) = (x(0), x(1));
            if let Some(a) = def_of::<O, complex::AddOp<'a>>(ssa, l)
                && r == ssa.operand(a, 1)
            {
                return value(ssa.operand(a, 0));
            }
            if parts(constant_value(ssa, r).as_ref()).is_some_and(|p| p.iter().all(|f| f.is_zero())) {
                return value(l);
            }
            FoldResult::Failed
        }
        Kind::Neg | Kind::Log | Kind::Exp | Kind::Conj => {
            let undoes = match k {
                Kind::Log => def_of::<O, complex::ExpOp<'a>>(ssa, x(0)),
                Kind::Exp => def_of::<O, complex::LogOp<'a>>(ssa, x(0)),
                Kind::Neg => def_of::<O, complex::NegOp<'a>>(ssa, x(0)),
                _ => def_of::<O, complex::ConjOp<'a>>(ssa, x(0)),
            };
            undoes.map_or(FoldResult::Failed, |p| value(ssa.operand(p, 0)))
        }
        Kind::Mul => match parts(constant_value(ssa, x(1)).as_ref()) {
            Some([re, im]) if im.is_zero() && re.is_one() => value(x(0)),
            _ => FoldResult::Failed,
        },
        Kind::Div => {
            let lhs = parts(c[0].as_ref());
            if let (Some([re, im]), Some(Attribute::Array(xs))) = (lhs, &c[0])
                && (re.is_nan() || im.is_nan())
            {
                let nan = xs[usize::from(!re.is_nan())].clone();
                return Folded::Attr(Attribute::Array(vec![nan.clone(), nan])).into();
            }
            let Some([re, im]) = parts(c[1].as_ref()) else { return FoldResult::Failed };
            if !im.is_zero() || !re.is_one() {
                return FoldResult::Failed;
            }
            let fmf = mlirformat::Registry::prop(ssa.op(op), "fastmath");
            if lhs.is_some() || Fmf::from(fmf.as_ref()).nnan() {
                return value(x(0));
            }
            FoldResult::Failed
        }
    }
}
