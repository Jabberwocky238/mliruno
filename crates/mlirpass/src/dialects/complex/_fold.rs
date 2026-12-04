use alloc::vec;
use mlirformat::arith;

use mlirformat::{ApFloat, Attribute, Type};

use crate::{Body, Fmf, Fold, Folded, OpId, ValueId};
use mlirformat::complex;

#[derive(Clone, Copy)]
enum Op {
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

crate::patterns::canonicalize::op_folds!(implement_folds, ComplexCanon::fold;
    complex::ConstantOp => Op::Constant,
    complex::BitcastOp => Op::Bitcast,
    complex::CreateOp => Op::Create,
    complex::ReOp => Op::Re,
    complex::ImOp => Op::Im,
    complex::AddOp => Op::Add,
    complex::SubOp => Op::Sub,
    complex::NegOp => Op::Neg,
    complex::LogOp => Op::Log,
    complex::ExpOp => Op::Exp,
    complex::ConjOp => Op::Conj,
    complex::MulOp => Op::Mul,
    complex::DivOp => Op::Div,
);

pub struct ComplexCanon;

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

impl ComplexCanon {
    fn parts<'s>(a: Option<&'s Attribute<'_>>) -> Option<[Part<'s>; 2]> {
        let Some(Attribute::Array(xs)) = a else { return None };
        let [re, im] = &xs[..] else { return None };
        let part = |x: &'s Attribute<'_>| -> Option<Part<'s>> {
            let (Attribute::Float { lit, ty } | Attribute::Int { lit, ty: ty @ Some(Type::Float(_)) }) = x else { return None };
            let kind = match ty {
                None => mlirformat::FloatKind::F64,
                Some(Type::Float(k)) => *k,
                Some(_) => return None,
            };
            Some(if ApFloat::supported(kind) { Part::Value(ApFloat::parse(kind, lit)?) } else { Part::Literal(lit) })
        };
        Some([part(re)?, part(im)?])
    }

    fn constant_value<'a>(b: &Body<'a>, v: ValueId) -> Option<Attribute<'a>> {
        b.def_of::<complex::ConstantOp>(v).and_then(|c| b[c].get("value"))
    }

    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], k: Op) -> Fold<'a> {
        let d = &b[op];
        let value = |v: ValueId| Folded::Value(v).into();
        match k {
            Op::Constant => d.get("value").map_or(Fold::Failed, |a| Folded::Attr(a).into()),
            Op::Bitcast if b[d.operands()[0]].ty == b[d.results[0]].ty => value(d.operands()[0]),
            Op::Create => match (b.def_of::<complex::ReOp>(d.operands()[0]), b.def_of::<complex::ImOp>(d.operands()[1])) {
                (Some(re), Some(im)) if b[re].operands()[0] == b[im].operands()[0] => value(b[re].operands()[0]),
                _ => Fold::Failed,
            },
            Op::Re | Op::Im => {
                let i = usize::from(matches!(k, Op::Im));
                if let Some(Attribute::Array(xs)) = &c[0]
                    && xs.len() == 2
                {
                    return Folded::Attr(xs[i].clone()).into();
                }
                b.def_of::<complex::CreateOp>(d.operands()[0]).map_or(Fold::Failed, |cr| value(b[cr].operands()[i]))
            }
            Op::Add => {
                let (l, r) = (d.operands()[0], d.operands()[1]);
                if let Some(s) = b.def_of::<complex::SubOp>(l)
                    && r == b[s].operands()[1]
                {
                    return value(b[s].operands()[0]);
                }
                if let Some(s) = b.def_of::<complex::SubOp>(r)
                    && l == b[s].operands()[1]
                {
                    return value(b[s].operands()[0]);
                }
                if Self::parts(Self::constant_value(b, r).as_ref()).is_some_and(|p| p.iter().all(|f| f.is_zero())) {
                    return value(l);
                }
                Fold::Failed
            }
            Op::Sub => {
                let (l, r) = (d.operands()[0], d.operands()[1]);
                if let Some(a) = b.def_of::<complex::AddOp>(l)
                    && r == b[a].operands()[1]
                {
                    return value(b[a].operands()[0]);
                }
                if Self::parts(Self::constant_value(b, r).as_ref()).is_some_and(|p| p.iter().all(|f| f.is_zero())) {
                    return value(l);
                }
                Fold::Failed
            }
            Op::Neg | Op::Log | Op::Exp | Op::Conj => {
                let x = d.operands()[0];
                let undoes = match k {
                    Op::Log => b.def_of::<complex::ExpOp>(x),
                    Op::Exp => b.def_of::<complex::LogOp>(x),
                    Op::Neg => b.def_of::<complex::NegOp>(x),
                    _ => b.def_of::<complex::ConjOp>(x),
                };
                undoes.map_or(Fold::Failed, |p| value(b[p].operands()[0]))
            }
            Op::Mul => match Self::parts(Self::constant_value(b, d.operands()[1]).as_ref()) {
                Some([re, im]) if im.is_zero() && re.is_one() => value(d.operands()[0]),
                _ => Fold::Failed,
            },
            Op::Div => {
                let lhs = Self::parts(c[0].as_ref());
                if let (Some([re, im]), Some(Attribute::Array(xs))) = (lhs, &c[0])
                    && (re.is_nan() || im.is_nan())
                {
                    let nan = xs[usize::from(!re.is_nan())].clone();
                    return Folded::Attr(Attribute::Array(vec![nan.clone(), nan])).into();
                }
                let Some([re, im]) = Self::parts(c[1].as_ref()) else { return Fold::Failed };
                if !im.is_zero() || !re.is_one() {
                    return Fold::Failed;
                }
                if lhs.is_some() || Fmf::from(d.get("fastmath").as_ref()).nnan() {
                    return value(d.operands()[0]);
                }
                Fold::Failed
            }
            Op::Bitcast => Fold::Failed,
        }
    }

    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        Body::complex_constant(value, ty).or_else(|| crate::ArithCanon::materialize(value, ty))
    }
}

#[crate::patterns]
impl ComplexCanon {
    #[rewrite(complex::BitcastOp)]
    fn merge_complex_bitcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: OpId, _: complex::BitcastOp<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        let src = b[op].operands()[0];
        let (complex, from) = if let Some(d) = b.def_of::<complex::BitcastOp>(src) {
            let from = b[d].operands()[0];
            (matches!(ty, Type::Complex(_)) || matches!(b[from].ty, Type::Complex(_)), from)
        } else if let Some(d) = b.def_of::<arith::Bitcast>(src) {
            (true, b[d].operands()[0])
        } else {
            return false;
        };
        let ft = b[from].ty.clone();
        if complex {
            rw.replace_by(op, complex::BitcastOp { operand: from, in_ty: ft, result: ty, ..Default::default() });
        } else {
            rw.replace_by(op, arith::Bitcast { input: from, in_ty: ft, out: ty, ..Default::default() });
        }
        true
    }

    #[rewrite(arith::Bitcast)]
    fn merge_arith_bitcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: OpId, _: arith::Bitcast<'a>) -> bool {
        let b = &*rw.body;
        let Some(d) = b.def_of::<complex::BitcastOp>(b[op].operands()[0]) else { return false };
        let (from, ty) = (b[d].operands()[0], b[b[op].results[0]].ty.clone());
        rw.replace_by(op, complex::BitcastOp { operand: from, in_ty: rw.body[from].ty.clone(), result: ty, ..Default::default() });
        true
    }

    #[rewrite(complex::ReOp, name = "FoldComponentNegRe")]
    fn fold_component_neg_re<'a>(rw: &mut crate::Rewriter<'_, '_>, op: OpId, _: complex::ReOp<'a>) -> bool {
        Self::component_neg(rw, op, 0)
    }

    #[rewrite(complex::ImOp, name = "FoldComponentNegIm")]
    fn fold_component_neg_im<'a>(rw: &mut crate::Rewriter<'_, '_>, op: OpId, _: complex::ImOp<'a>) -> bool {
        Self::component_neg(rw, op, 1)
    }
}

impl ComplexCanon {
    fn component_neg(rw: &mut crate::Rewriter<'_, '_>, op: OpId, part: usize) -> bool {
        let b = &*rw.body;
        let Some(neg) = b.def_of::<complex::NegOp>(b[op].operands()[0]) else { return false };
        let Some(create) = b.def_of::<complex::CreateOp>(b[neg].operands()[0]) else { return false };
        let (v, ty) = (b[create].operands()[part], b[b[op].results[0]].ty.clone());
        rw.replace_by(op, arith::NegF { operand: v, fastmath: Some(Fmf::NONE.attr()), result: ty, ..Default::default() });
        true
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(MergeComplexBitcast).add(MergeArithBitcast).add(FoldComponentNegIm).add(FoldComponentNegRe);
    }
}
