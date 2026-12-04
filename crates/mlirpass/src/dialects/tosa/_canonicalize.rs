use alloc::vec::Vec;

use mlirformat::{Attribute, Dim, FloatKind, Signedness, Type, UniformQuantized};

use crate::patterns::Broadcast;
use crate::{Body, Fold, Folded, OpId, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};
use mlirformat::{tensor, tosa};

const INFERABLE_DIM: i64 = -1;

#[derive(Clone, Copy)]
enum ShapeFold {
    Add,
    Sub,
    Mul,
    DivCeil,
    DivFloor,
    Mod,
    Max,
    Min,
    Exp2,
    Log2Ceil,
    Log2Floor,
}

impl ShapeFold {
    fn div(a: ApInt, b: ApInt, unsigned: bool, ceil: bool) -> Option<ApInt> {
        if b.is_zero() {
            return None;
        }
        let one = ApInt::new(a.width, 1);
        if unsigned {
            let (q, r) = (a.udiv(b)?, a.urem(b)?);
            return Some(if ceil && !r.is_zero() { q.add(one) } else { q });
        }
        let (q, overflow) = a.sdiv_ov(b)?;
        if overflow {
            return None;
        }
        let r = a.srem(b)?;
        Some(if ceil && !r.is_zero() && a.is_negative() == b.is_negative() { q.add(one) } else { q })
    }

    fn binary(self, a: ApInt, b: ApInt) -> Option<ApInt> {
        let ov = |(r, o): (ApInt, bool)| (!o).then_some(r);
        match self {
            ShapeFold::Add => ov(a.sadd_ov(b)),
            ShapeFold::Sub => ov(a.ssub_ov(b)),
            ShapeFold::Mul if a.is_zero() || b.is_zero() => Some(ApInt::zero(a.width)),
            ShapeFold::Mul => ov(a.smul_ov(b)),
            ShapeFold::DivCeil | ShapeFold::DivFloor if a.is_negative() || b.is_negative() || b.is_zero() => None,
            ShapeFold::DivCeil => Self::div(a, b, false, true),
            ShapeFold::DivFloor => Self::div(a, b, false, false),
            ShapeFold::Mod if a.is_negative() || b.is_negative() || b.is_zero() => None,
            ShapeFold::Mod => a.srem(b),
            ShapeFold::Max => Some(if a.signed() >= b.signed() { a } else { b }),
            ShapeFold::Min => Some(if a.signed() <= b.signed() { a } else { b }),
            _ => None,
        }
    }

    fn unary(self, v: ApInt) -> Option<ApInt> {
        let bits = v.width;
        match self {
            ShapeFold::Exp2 if v.is_negative() || v.signed() >= i128::from(bits) => None,
            ShapeFold::Exp2 => Some(ApInt::new(bits, 1).shl(v.signed() as u32)),
            ShapeFold::Log2Ceil | ShapeFold::Log2Floor if v.is_negative() || v.is_zero() => None,
            ShapeFold::Log2Floor => Some(ApInt::new(bits, i128::from(v.log2()))),
            ShapeFold::Log2Ceil => Some(ApInt::new(bits, i128::from(if v.is_one() { 0 } else { bits - v.sub(ApInt::new(bits, 1)).count_leading_zeros() }))),
            _ => None,
        }
    }
}

struct Tf<'b, 'c, 'a> {
    b: &'b mut Body<'a>,
    op: OpId,
    c: &'c [Option<Attribute<'a>>],
}

impl<'a> Tf<'_, '_, 'a> {
    fn operand(&self, i: usize) -> ValueId {
        self.b[self.op].operands()[i]
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.b[v].ty.clone()
    }

    fn result_ty(&self) -> Type<'a> {
        self.ty(self.b[self.op].results[0])
    }

    fn dense(&self, i: usize) -> Option<Const<'a>> {
        Const::try_from(self.c.get(i)?.as_ref()?).ok().filter(|k| k.elements)
    }

    fn splat(k: &Const<'_>) -> Option<Scalar> {
        let first = *k.values.first()?;
        k.values.iter().all(|v| *v == first).then_some(first)
    }

    fn dims(t: &Type<'_>) -> Option<Vec<Option<i64>>> {
        Some(t.shape()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect())
    }

    fn storage(t: &Type<'a>) -> Type<'a> {
        UniformQuantized::try_from(t).map_or_else(|()| t.clone(), |q| q.storage_type())
    }

    fn ints_of(b: &Body<'a>, v: ValueId) -> Option<Vec<i64>> {
        Const::try_from(&b.constant_of(v)?).ok().filter(|k| k.elements)?.ints()
    }

    fn is_static(t: &Type<'_>) -> bool {
        Self::dims(t).is_some_and(|d| d.iter().all(Option::is_some))
    }

    fn dims64(t: &Type<'_>) -> Option<Vec<i64>> {
        Some(Self::dims(t)?.into_iter().map(|d| d.unwrap_or(Dim::DYNAMIC)).collect())
    }

    fn broadcastable(&self, vs: &[ValueId]) -> bool {
        let shapes: Option<Vec<Vec<i64>>> = vs.iter().map(|v| Self::dims64(&self.b[*v].ty)).collect();
        shapes.is_some_and(|s| Broadcast::known(&s))
    }

    fn input_if_same(&self, input: ValueId) -> Fold<'a> {
        if self.b[input].ty == self.result_ty() { Self::value(input) } else { Fold::Failed }
    }

    fn unsigned(t: &Type<'_>) -> bool {
        matches!(t.element_type(), Type::Integer { signedness: Signedness::Unsigned, .. })
    }

    fn int_attr(&self, name: &str) -> Option<i64> {
        match self.b[self.op].get(name)? {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    fn value(v: ValueId) -> Fold<'a> {
        Folded::Value(v).into()
    }

    fn attr(k: Const<'a>) -> Fold<'a> {
        Folded::Attr(k.into()).into()
    }

    fn splat_of(s: Scalar, ty: Type<'a>) -> Fold<'a> {
        Self::attr(Const::splat(s, ty))
    }

    fn splat_zero(k: Option<&Const<'_>>) -> bool {
        match k.and_then(Self::splat) {
            Some(Scalar::Int(i)) => i.is_zero(),
            Some(Scalar::Float(f)) => f.is_zero(),
            _ => false,
        }
    }

    fn splat_one(k: Option<&Const<'_>>, shift: i64) -> bool {
        match k.and_then(Self::splat) {
            Some(Scalar::Int(i)) => i.signed() == 1i128 << shift,
            Some(Scalar::Float(f)) => f.to_f64() == 1.0,
            _ => false,
        }
    }

    fn binary(&self, ty: Type<'a>, int: impl Fn(ApInt, ApInt, bool) -> Option<Scalar>, float: impl Fn(ApFloat, ApFloat) -> Option<Scalar>) -> Fold<'a> {
        let (Some(l), Some(r)) = (self.dense(0), self.dense(1)) else { return Fold::Failed };
        if !Self::is_static(&ty) || l.ty.element_type() != r.ty.element_type() {
            return Fold::Failed;
        }
        let (Some(ls), Some(rs)) = (Self::splat(&l), Self::splat(&r)) else { return Fold::Failed };
        let unsigned = Self::unsigned(&l.ty);
        let s = match (ls, rs) {
            (Scalar::Int(a), Scalar::Int(b)) => int(a, b, unsigned),
            (Scalar::Float(a), Scalar::Float(b)) => float(a, b),
            _ => None,
        };
        s.map_or(Fold::Failed, |s| Self::splat_of(s, ty))
    }

    fn bool(b: bool) -> Option<Scalar> {
        Some(Scalar::Int(ApInt::new(1, i128::from(b))))
    }

    fn fold(self, kind: TosaFold) -> Fold<'a> {
        match kind {
            TosaFold::Const | TosaFold::ConstShape => self.b[self.op].get("values").map_or(Fold::Failed, |a| Folded::Attr(a).into()),
            TosaFold::Add | TosaFold::Sub => self.add_sub(kind == TosaFold::Add),
            TosaFold::Mul => self.mul(),
            TosaFold::Intdiv => self.int_div(),
            TosaFold::Greater => self.binary(self.result_ty(), |a, b, u| Self::bool(if u { a.ucmp(b) } else { a.scmp(b) }.is_gt()), |a, b| Self::bool(a.compare(b) == Some(core::cmp::Ordering::Greater))),
            TosaFold::GreaterEqual => self.binary(self.result_ty(), |a, b, u| Self::bool(if u { a.ucmp(b) } else { a.scmp(b) }.is_ge()), |a, b| Self::bool(matches!(a.compare(b), Some(core::cmp::Ordering::Greater | core::cmp::Ordering::Equal)))),
            TosaFold::Equal => self.equal(),
            TosaFold::Cast => self.cast(),
            TosaFold::ReduceAll | TosaFold::ReduceAny | TosaFold::ReduceMax | TosaFold::ReduceMin | TosaFold::ReduceProduct | TosaFold::ReduceSum => self.reduce(),
            TosaFold::Reshape => self.reshape(),
            TosaFold::Pad => self.pad(),
            TosaFold::Resize => self.resize(),
            TosaFold::Reverse => self.reverse(),
            TosaFold::Slice => self.slice(),
            TosaFold::Select => self.select(),
            TosaFold::Tile => self.tile(),
            TosaFold::Transpose => self.transpose(),
            TosaFold::Negate => self.negate(),
            TosaFold::Abs => {
                let input = self.operand(0);
                if self.b.def_of::<tosa::AbsOp>(input).is_some() { self.input_if_same(input) } else { Fold::Failed }
            }
            TosaFold::Reciprocal => self.reciprocal(),
            TosaFold::Argmax => self.argmax(),
            TosaFold::Dim => self.dim(),
            TosaFold::AddShape => self.shape_binary(ShapeFold::Add),
            TosaFold::SubShape => self.shape_binary(ShapeFold::Sub),
            TosaFold::MulShape => self.shape_binary(ShapeFold::Mul),
            TosaFold::DivCeilShape => self.shape_binary(ShapeFold::DivCeil),
            TosaFold::DivFloorShape => self.shape_binary(ShapeFold::DivFloor),
            TosaFold::ModShape => self.shape_binary(ShapeFold::Mod),
            TosaFold::MaxShape => self.shape_binary(ShapeFold::Max),
            TosaFold::MinShape => self.shape_binary(ShapeFold::Min),
            TosaFold::Exp2Shape => self.shape_unary(ShapeFold::Exp2),
            TosaFold::Log2CeilShape => self.shape_unary(ShapeFold::Log2Ceil),
            TosaFold::Log2FloorShape => self.shape_unary(ShapeFold::Log2Floor),
            TosaFold::ConcatShape => self.concat_shape(),
            TosaFold::SliceShape => self.slice_shape(),
        }
    }

    fn add_sub(&self, add: bool) -> Fold<'a> {
        let (lt, rt, ty) = (self.ty(self.operand(0)), self.ty(self.operand(1)), self.result_ty());
        if Self::dims(&lt).is_none() || Self::dims(&rt).is_none() || Self::dims(&ty).is_none() {
            return Fold::Failed;
        }
        let bc = self.broadcastable(&[self.operand(0), self.operand(1)]);
        if bc && lt == ty && Self::splat_zero(self.dense(1).as_ref()) {
            return Self::value(self.operand(0));
        }
        if add && bc && rt == ty && Self::splat_zero(self.dense(0).as_ref()) {
            return Self::value(self.operand(1));
        }
        let ov = |(r, o): (ApInt, bool)| (!o).then_some(Scalar::Int(r));
        if add {
            self.binary(ty, |a, b, u| ov(if u { a.uadd_ov(b) } else { a.sadd_ov(b) }), |a, b| Some(Scalar::Float(a.add(b))))
        } else {
            self.binary(ty, |a, b, u| ov(if u { a.usub_ov(b) } else { a.ssub_ov(b) }), |a, b| Some(Scalar::Float(a.sub(b))))
        }
    }

    fn mul(&self) -> Fold<'a> {
        let (lt, rt, ty) = (self.ty(self.operand(0)), self.ty(self.operand(1)), self.result_ty());
        if Self::dims(&lt).is_none() || Self::dims(&rt).is_none() || Self::dims(&ty).is_none() {
            return Fold::Failed;
        }
        let elem = ty.element_type().clone();
        let mut shift = 0i64;
        if matches!(elem, Type::Integer { width: 32, .. }) && self.b[self.op].operands().len() > 2 {
            let Some(s) = self.dense(2) else { return Fold::Failed };
            shift = s.values.first().and_then(|v| v.int()).map_or(0, |i| i.signed() as i64);
        }
        let (l, r) = (self.dense(0), self.dense(1));
        if rt == ty && Self::splat_zero(l.as_ref()) && Self::is_static(&ty) {
            return Self::splat_of(l.as_ref().and_then(Self::splat).expect("a splat"), ty);
        }
        if lt == ty && Self::splat_zero(r.as_ref()) && Self::is_static(&ty) {
            return Self::splat_of(r.as_ref().and_then(Self::splat).expect("a splat"), ty);
        }
        let bc = self.broadcastable(&[self.operand(0), self.operand(1)]);
        if bc && rt == ty && Self::splat_one(l.as_ref(), shift) {
            return Self::value(self.operand(1));
        }
        if bc && lt == ty && Self::splat_one(r.as_ref(), shift) {
            return Self::value(self.operand(0));
        }
        let (Some(l), Some(r)) = (l, r) else { return Fold::Failed };
        let (Some(ls), Some(rs)) = (Self::splat(&l), Self::splat(&r)) else { return Fold::Failed };
        let s = match (ls, rs) {
            (Scalar::Int(a), Scalar::Int(b)) if shift == 0 => Some(Scalar::Int(a.mul(b))),
            (Scalar::Int(a), Scalar::Int(b)) => {
                let w = elem.int_width().map_or(32, |w| w.0);
                let p = a.signed() * b.signed();
                if i64::try_from(p).is_err() {
                    return Fold::Failed;
                }
                let mut p = p + (1i128 << (shift - 1));
                p >>= shift;
                (i128::from(i32::MIN)..=i128::from(i32::MAX)).contains(&p).then(|| Scalar::Int(ApInt::new(w, p)))
            }
            (Scalar::Float(a), Scalar::Float(b)) => Some(Scalar::Float(a.mul(b))),
            _ => None,
        };
        s.map_or(Fold::Failed, |s| Self::splat_of(s, ty))
    }

    fn int_div(&self) -> Fold<'a> {
        let (lt, rt, ty) = (self.ty(self.operand(0)), self.ty(self.operand(1)), self.result_ty());
        if Self::dims(&ty).is_none() || Self::dims(&lt).is_none() || Self::dims(&rt).is_none() || lt.element_type() != rt.element_type() {
            return Fold::Failed;
        }
        let (l, r) = (self.dense(0), self.dense(1));
        let (ls, rs) = (l.as_ref().and_then(Self::splat), r.as_ref().and_then(Self::splat));
        if let (Some(Scalar::Int(z)), Some(Scalar::Int(d))) = (ls, rs)
            && Self::is_static(&ty)
            && z.is_zero()
            && !d.is_zero()
        {
            return Self::splat_of(Scalar::Int(z), ty);
        }
        if let Some(Scalar::Int(o)) = rs
            && o.is_one()
            && lt == ty
            && self.broadcastable(&[self.operand(0), self.operand(1)])
        {
            return Self::value(self.operand(0));
        }
        match (ls, rs) {
            (Some(Scalar::Int(a)), Some(Scalar::Int(b))) if !b.is_zero() => ShapeFold::div(a, b, Self::unsigned(&ty), false).map_or(Fold::Failed, |q| Self::splat_of(Scalar::Int(q), ty)),
            _ => Fold::Failed,
        }
    }

    fn equal(&self) -> Fold<'a> {
        let ty = self.result_ty();
        let lt = self.ty(self.operand(0));
        if matches!(lt.element_type(), Type::Integer { .. }) && Self::is_static(&ty) && self.operand(0) == self.operand(1) {
            return Self::splat_of(Scalar::Int(ApInt::new(1, 1)), ty);
        }
        self.binary(ty, |a, b, _| Self::bool(a == b), |a, b| Self::bool(a.compare(b) == Some(core::cmp::Ordering::Equal)))
    }

    fn cast(&self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        let it = self.ty(input);
        if it == ty {
            return Self::value(input);
        }
        if !Self::is_static(&ty) {
            return Fold::Failed;
        }
        let Some(s) = self.dense(0).as_ref().and_then(Self::splat) else { return Fold::Failed };
        let (ie, oe) = (it.element_type().clone(), ty.element_type().clone());
        let out = match (s, &ie, &oe) {
            (Scalar::Float(f), _, Type::Float(k)) => f.convert(*k).map(Scalar::Float),
            (Scalar::Int(i), Type::Integer { signedness, .. }, Type::Float(k)) => {
                let x = if *signedness == Signedness::Unsigned { i.unsigned() as f64 } else { i.signed() as f64 };
                let f = if *k == FloatKind::F32 {
                    let y = if *signedness == Signedness::Unsigned { i.unsigned() as f32 } else { i.signed() as f32 };
                    ApFloat::from_bits(*k, u64::from(y.to_bits()))
                } else {
                    ApFloat::from_f64(*k, x)
                };
                f.map(Scalar::Float)
            }
            (Scalar::Float(f), _, Type::Integer { width, .. }) => {
                let x = f.to_f64();
                x.is_finite().then(|| Scalar::Int(ApInt::new(*width, libm::rint(x) as i128)))
            }
            (Scalar::Int(i), Type::Integer { width: iw, signedness }, Type::Integer { width: ow, .. }) => Some(Scalar::Int(if *ow == 1 {
                ApInt::new(1, i128::from(!i.is_zero()))
            } else if iw > ow {
                i.trunc(*ow)
            } else if *signedness == Signedness::Unsigned || *iw == 1 {
                i.zext(*ow)
            } else {
                i.sext(*ow)
            })),
            _ => None,
        };
        out.map_or(Fold::Failed, |s| Self::splat_of(s, ty))
    }

    fn reduce(&self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        let it = self.ty(input);
        let Some(dims) = Self::dims(&it) else { return Fold::Failed };
        if it != ty {
            return Fold::Failed;
        }
        let axis = self.int_attr("axis").unwrap_or(0) as usize;
        if dims.is_empty() || dims.get(axis) == Some(&Some(1)) { Self::value(input) } else { Fold::Failed }
    }

    fn reshape(self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        let it = self.ty(input);
        let (Some(id), Some(_)) = (Self::dims(&it), Self::dims(&ty)) else { return Fold::Failed };
        if it == ty && id.iter().filter(|d| d.is_none()).count() < 2 {
            return Self::value(input);
        }
        if let Some(inner) = self.b.def_of::<tosa::ReshapeOp>(input) {
            let src = self.b[inner].operands()[0];
            self.b.set_operand(self.op, 0, src);
            return Fold::InPlace;
        }
        let Some(k) = self.dense(0) else { return Fold::Failed };
        if !Self::is_static(&ty) {
            return Fold::Failed;
        }
        if let Some(s) = Self::splat(&k) {
            return Self::splat_of(s, ty);
        }
        if self.b[input].uses.len() != 1 {
            return Fold::Failed;
        }
        Self::attr(Const { ty, ..k })
    }

    fn pad(&self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        if self.ty(input) == ty && matches!(self.dense(1).as_ref().and_then(Self::splat), Some(Scalar::Int(i)) if i.is_zero()) {
            return Self::value(input);
        }
        Fold::Failed
    }

    fn resize(&self) -> Fold<'a> {
        let ints = |i: usize| self.dense(i)?.ints();
        let (Some(scale), Some(offset), Some(border)) = (ints(1), ints(2), ints(3)) else { return Fold::Failed };
        if scale.len() != 4 || offset.len() != 2 || border.len() != 2 || scale[0] != scale[1] || scale[2] != scale[3] || offset.iter().chain(&border).any(|x| *x != 0) {
            return Fold::Failed;
        }
        let input = self.operand(0);
        if self.ty(input) == self.result_ty() { Self::value(input) } else { Fold::Failed }
    }

    fn reverse(&self) -> Fold<'a> {
        let input = self.operand(0);
        let splat = self.dense(0).as_ref().and_then(Self::splat).is_some();
        let axis = self.int_attr("axis").unwrap_or(0) as usize;
        match Self::dims(&self.ty(input)) {
            Some(d) if splat || d.get(axis) == Some(&Some(1)) => self.input_if_same(input),
            _ => Fold::Failed,
        }
    }

    fn slice(&self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        let it = self.ty(input);
        let (Some(_), Some(od)) = (Self::dims(&it), Self::dims(&ty)) else { return Fold::Failed };
        if it == ty && Self::is_static(&it) {
            return Self::value(input);
        }
        let Some(start) = Self::ints_of(self.b, self.operand(1)) else { return Fold::Failed };
        if start.iter().all(|s| *s == 0) {
            let Some(size) = Self::ints_of(self.b, self.operand(2)) else { return Fold::Failed };
            let id = Self::dims(&it).unwrap_or_default();
            if size.iter().enumerate().all(|(i, s)| *s == INFERABLE_DIM || id.get(i).copied().flatten() == Some(*s)) {
                return Self::value(input);
            }
        }
        let Some(k) = self.dense(0) else { return Fold::Failed };
        if let Some(s) = Self::splat(&k)
            && Self::is_static(&ty)
        {
            return Self::splat_of(s, ty);
        }
        if Self::is_static(&it) && Self::is_static(&ty) && od.iter().map(|d| d.unwrap_or(0)).product::<i64>() == 1 {
            let Some(shape) = Self::dims(&it) else { return Fold::Failed };
            let mut index = 0i64;
            for (s, d) in start.iter().zip(&shape) {
                index = index * d.unwrap_or(1) + s;
            }
            return Self::splat_of(k.at(index as usize), ty);
        }
        Fold::Failed
    }

    fn select(&self) -> Fold<'a> {
        let ops = self.b[self.op].operands();
        if ops.iter().any(|v| Self::dims(&self.b[*v].ty).is_none()) {
            return Fold::Failed;
        }
        let (pred, on_true, on_false, ty) = (ops[0], ops[1], ops[2], self.result_ty());
        if on_true == on_false && self.b[on_true].ty == ty && self.broadcastable(&[pred, on_true]) {
            return Self::value(on_true);
        }
        let Some(Scalar::Int(p)) = self.dense(0).as_ref().and_then(Self::splat) else { return Fold::Failed };
        let chosen = if p.is_zero() { on_false } else { on_true };
        if self.b[chosen].ty == ty && self.broadcastable(&ops) { Self::value(chosen) } else { Fold::Failed }
    }

    fn tile(&self) -> Fold<'a> {
        let input = self.operand(0);
        if self.ty(input) != self.result_ty() {
            return Fold::Failed;
        }
        match self.dense(1) {
            Some(m) if m.values.iter().all(|v| v.int().is_some_and(|i| i.signed() == 1)) => Self::value(input),
            _ => Fold::Failed,
        }
    }

    fn transpose(&self) -> Fold<'a> {
        let (input, ty) = (self.operand(0), self.result_ty());
        if let Some(k) = self.dense(0)
            && let Some(s) = Self::splat(&k)
            && Self::is_static(&ty)
            && k.ty.element_type() == ty.element_type()
        {
            return Self::splat_of(s, ty);
        }
        let perms: Vec<i64> = match self.b[self.op].get("perms") {
            Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => return Fold::Failed,
        };
        if perms.iter().enumerate().all(|(i, p)| *p == i as i64) { self.input_if_same(input) } else { Fold::Failed }
    }

    fn zero_point(&self, v: ValueId) -> bool {
        let Some(a) = self.b.constant_of(v) else { return false };
        Const::try_from(&a).ok().is_some_and(|k| k.values.iter().all(|s| match s {
            Scalar::Int(i) => i.is_zero(),
            Scalar::Float(f) => f.is_zero(),
            Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => false,
        }))
    }

    fn negate(&self) -> Fold<'a> {
        let Some(inner) = self.b.def_of::<tosa::NegateOp>(self.operand(0)) else { return Fold::Failed };
        let zps_operands0 = self.b[self.op].operands();
        let zps_operands1 = self.b[inner].operands();
        let zps = zps_operands0[1..].iter().chain(&zps_operands1[1..]);
        if zps.clone().count() != 4 || !zps.into_iter().all(|v| self.zero_point(*v)) {
            return Fold::Failed;
        }
        self.input_if_same(self.b[inner].operands()[0])
    }

    fn shape_values(&self, v: ValueId) -> Option<Const<'a>> {
        let def = self.b.def_of::<tosa::ConstShapeOp>(v)?;
        Const::try_from(&self.b[def].get("values")?).ok().filter(|k| k.elements)
    }

    fn elements(k: &Const<'_>) -> Option<Vec<ApInt>> {
        let n = if k.is_splat() { k.ty.element_count()? } else { k.values.len() };
        (0..n).map(|i| k.at(i).int()).collect()
    }

    fn index_tensor(values: Vec<ApInt>) -> Fold<'a> {
        let n = values.len() as i64;
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::Tensor, shape: Some(alloc::vec![Dim::Static(n)]), elem: Type::Index.into(), extras: Vec::new() }));
        Self::attr(Const { ty, values: values.into_iter().map(Scalar::Int).collect(), elements: true })
    }

    fn shape_binary(&self, f: ShapeFold) -> Fold<'a> {
        let (Some(l), Some(r)) = (self.shape_values(self.operand(0)), self.shape_values(self.operand(1))) else { return Fold::Failed };
        if !Self::is_static(&l.ty) || l.ty.element_type() != r.ty.element_type() {
            return Fold::Failed;
        }
        let (Some(ls), Some(rs)) = (Self::elements(&l), Self::elements(&r)) else { return Fold::Failed };
        let out: Option<Vec<ApInt>> = ls.into_iter().zip(rs).map(|(a, b)| f.binary(a, b)).collect();
        out.map_or(Fold::Failed, |v| Self::attr(Const { ty: l.ty, values: v.into_iter().map(Scalar::Int).collect(), elements: true }))
    }

    fn shape_unary(&self, f: ShapeFold) -> Fold<'a> {
        let Some(k) = self.shape_values(self.operand(0)) else { return Fold::Failed };
        let Some(vs) = Self::elements(&k).filter(|_| Self::is_static(&k.ty)) else { return Fold::Failed };
        let out: Option<Vec<ApInt>> = vs.into_iter().map(|v| f.unary(v)).collect();
        out.map_or(Fold::Failed, |v| Self::attr(Const { ty: k.ty, values: v.into_iter().map(Scalar::Int).collect(), elements: true }))
    }

    fn dim(&self) -> Fold<'a> {
        let axis = self.int_attr("axis").unwrap_or(0) as usize;
        match Self::dims(&self.ty(self.operand(0))).and_then(|d| d.get(axis).copied().flatten()) {
            Some(n) => Self::index_tensor(alloc::vec![ApInt::new(64, i128::from(n))]),
            None => Fold::Failed,
        }
    }

    fn concat_shape(&self) -> Fold<'a> {
        let ops = &self.b[self.op].operands();
        if ops.is_empty() {
            return Fold::Failed;
        }
        let mut all = Vec::new();
        for v in ops.iter() {
            let Some(vs) = self.shape_values(*v).as_ref().and_then(Self::elements) else { return Fold::Failed };
            all.extend(vs);
        }
        Self::index_tensor(all)
    }

    fn slice_shape(&self) -> Fold<'a> {
        let Some(vs) = self.shape_values(self.operand(0)).as_ref().and_then(Self::elements) else { return Fold::Failed };
        let one = |i: usize| Self::ints_of(self.b, self.operand(i)).and_then(|v| v.first().copied());
        let (Some(start), Some(size)) = (one(1), one(2)) else { return Fold::Failed };
        let (start, size) = (start as i32, size as i32);
        if size <= 0 || start < 0 || (start + size) as usize > vs.len() {
            return Fold::Failed;
        }
        Self::index_tensor(vs[start as usize..(start + size) as usize].to_vec())
    }

    fn reciprocal(&self) -> Fold<'a> {
        let ty = self.result_ty();
        if !Self::is_static(&ty) {
            return Fold::Failed;
        }
        match self.dense(0).as_ref().and_then(Self::splat) {
            Some(Scalar::Float(f)) => ApFloat::from_f64(f.kind, 1.0).map_or(Fold::Failed, |one| Self::splat_of(Scalar::Float(one.div(f)), ty)),
            _ => Fold::Failed,
        }
    }

    fn argmax(&self) -> Fold<'a> {
        let (it, ty) = (self.ty(self.operand(0)), self.result_ty());
        if !Self::is_static(&it) || !Self::is_static(&ty) {
            return Fold::Failed;
        }
        let axis = self.int_attr("axis").unwrap_or(0) as usize;
        let Type::Integer { width, .. } = *ty.element_type() else { return Fold::Failed };
        if Self::dims(&it).and_then(|d| d.get(axis).copied().flatten()) == Some(1) { Self::splat_of(Scalar::Int(ApInt::zero(width)), ty) } else { Fold::Failed }
    }
}

impl<'a> Tf<'_, '_, 'a> {
    /// Folds a `tosa.pad` feeding `input` into the padding `own` of `op`; `rebuild` makes `op` again
    /// from the pad's source, its type and the folded padding
    fn fold_pad(rw: &mut crate::Rewriter<'_, 'a>, op: OpId, input: ValueId, own: &Attribute<'a>, kernel: Option<&Attribute<'a>>, rebuild: &dyn Fn(ValueId, Type<'a>, Attribute<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        let pool = kernel.is_some();
        let b = &*rw.body;
        let Some(pad) = b.def_of::<tosa::PadOp>(input) else { return false };
        let own: Vec<i64> = match own {
            Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => return false,
        };
        let Some(p) = Tf::ints_of(b, b[pad].operands()[1]).filter(|p| own.len() == 4 && p.len() == 8) else { return false };
        if p[0] != 0 || p[1] != 0 || p[6] != 0 || p[7] != 0 {
            return false;
        }
        let folded = [p[2] + own[0], p[3] + own[1], p[4] + own[2], p[5] + own[3]];
        let kernel: Vec<i64> = match kernel {
            Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => Vec::new(),
        };
        if pool && (kernel.len() != 2 || folded[2] >= kernel[1] || folded[3] >= kernel[1] || folded[0] >= kernel[0] || folded[1] >= kernel[0]) {
            return false;
        }
        let constant = |v: ValueId| b.constant_of(v).and_then(|a| Const::try_from(&a).ok()).filter(|k| k.elements && k.ty.element_count() == Some(1));
        let Some(pad_const) = constant(b[pad].operands()[2]) else { return false };
        let ok = match (pad_const.at(0), pad_const.ty.element_type()) {
            (Scalar::Float(f), _) if pool => f.compare(ApFloat::largest(f.kind, true)) == Some(core::cmp::Ordering::Equal),
            (Scalar::Float(f), _) => f.to_f64() as f32 == 0.0,
            (Scalar::Int(i), Type::Integer { width, signedness }) if pool => i == if *signedness == Signedness::Unsigned { ApInt::zero(*width) } else { ApInt::signed_min(*width) },
            (Scalar::Int(i), _) if !pool => constant(b[op].operands()[3]).and_then(|z| z.at(0).int()).is_some_and(|z| z.signed() == i.signed()),
            _ => false,
        };
        if !ok || folded.iter().any(|v| *v > 8192) {
            return false;
        }
        let src = b[pad].operands()[0];
        let st = b[src].ty.clone();
        rw.replace_box(op, rebuild(src, st, Attribute::dense_i64(&folded)));
        true
    }
}

fn scalar_attr(a: Option<&Attribute<'_>>) -> Option<Scalar> {
    Const::try_from(a?).ok().filter(|k| !k.elements)?.splat_value()
}

fn dims_of(b: &Body<'_>, v: ValueId) -> Option<Vec<Option<i64>>> {
    Tf::dims(&b[v].ty)
}

fn perms(b: &Body<'_>, op: OpId) -> Vec<i64> {
    match b[op].get("perms") {
        Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.parse().ok()).collect(),
        _ => Vec::new(),
    }
}

pub struct TosaCanon;

/// The tosa ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum TosaFold {
    Const,
    ConstShape,
    Add,
    Sub,
    Mul,
    Intdiv,
    Greater,
    GreaterEqual,
    Equal,
    Cast,
    ReduceAll,
    ReduceAny,
    ReduceMax,
    ReduceMin,
    ReduceProduct,
    ReduceSum,
    Reshape,
    Pad,
    Resize,
    Reverse,
    Slice,
    Select,
    Tile,
    Transpose,
    Negate,
    Abs,
    Reciprocal,
    Argmax,
    Dim,
    AddShape,
    SubShape,
    MulShape,
    DivCeilShape,
    DivFloorShape,
    ModShape,
    MaxShape,
    MinShape,
    Exp2Shape,
    Log2CeilShape,
    Log2FloorShape,
    ConcatShape,
    SliceShape,
}

crate::patterns::canonicalize::op_folds!(implement_folds, TosaCanon::fold;
    tosa::ConstOp => TosaFold::Const,
    tosa::ConstShapeOp => TosaFold::ConstShape,
    tosa::AddOp => TosaFold::Add,
    tosa::SubOp => TosaFold::Sub,
    tosa::MulOp => TosaFold::Mul,
    tosa::IntDivOp => TosaFold::Intdiv,
    tosa::GreaterOp => TosaFold::Greater,
    tosa::GreaterEqualOp => TosaFold::GreaterEqual,
    tosa::EqualOp => TosaFold::Equal,
    tosa::CastOp => TosaFold::Cast,
    tosa::ReduceAllOp => TosaFold::ReduceAll,
    tosa::ReduceAnyOp => TosaFold::ReduceAny,
    tosa::ReduceMaxOp => TosaFold::ReduceMax,
    tosa::ReduceMinOp => TosaFold::ReduceMin,
    tosa::ReduceProductOp => TosaFold::ReduceProduct,
    tosa::ReduceSumOp => TosaFold::ReduceSum,
    tosa::ReshapeOp => TosaFold::Reshape,
    tosa::PadOp => TosaFold::Pad,
    tosa::ResizeOp => TosaFold::Resize,
    tosa::ReverseOp => TosaFold::Reverse,
    tosa::SliceOp => TosaFold::Slice,
    tosa::SelectOp => TosaFold::Select,
    tosa::TileOp => TosaFold::Tile,
    tosa::TransposeOp => TosaFold::Transpose,
    tosa::NegateOp => TosaFold::Negate,
    tosa::AbsOp => TosaFold::Abs,
    tosa::ReciprocalOp => TosaFold::Reciprocal,
    tosa::ArgMaxOp => TosaFold::Argmax,
    tosa::DimOp => TosaFold::Dim,
    tosa::AddShapeOp => TosaFold::AddShape,
    tosa::SubShapeOp => TosaFold::SubShape,
    tosa::MulShapeOp => TosaFold::MulShape,
    tosa::DivCeilShapeOp => TosaFold::DivCeilShape,
    tosa::DivFloorShapeOp => TosaFold::DivFloorShape,
    tosa::ModShapeOp => TosaFold::ModShape,
    tosa::MaxShapeOp => TosaFold::MaxShape,
    tosa::MinShapeOp => TosaFold::MinShape,
    tosa::Exp2ShapeOp => TosaFold::Exp2Shape,
    tosa::Log2CeilShapeOp => TosaFold::Log2CeilShape,
    tosa::Log2FloorShapeOp => TosaFold::Log2FloorShape,
    tosa::ConcatShapeOp => TosaFold::ConcatShape,
    tosa::SliceShapeOp => TosaFold::SliceShape,
);


struct Pool {
    kernel: Vec<i64>,
    stride: Vec<i64>,
    pad: Vec<i64>,
}

impl Pool {
    fn of(b: &Body<'_>, op: OpId) -> Self {
        let get = |n: &str| match b[op].get(n) {
            Some(Attribute::DenseArray { values, .. }) => values.iter().filter_map(|v| v.parse().ok()).collect(),
            _ => Vec::new(),
        };
        Pool { kernel: get("kernel"), stride: get("stride"), pad: get("pad") }
    }

    fn unit(&self) -> bool {
        self.kernel.iter().all(|k| *k == 1) && self.stride.iter().all(|s| *s == 1) && self.pad.iter().all(|p| *p == 0)
    }

    /// The kernel, stride and pad operands of an adaptive pool, when constant shapes, as dense arrays
    fn from_adaptive<'a>(b: &crate::Body<'a>, shapes: [ValueId; 3]) -> Option<[Attribute<'a>; 3]> {
        let shape = |v: ValueId| {
            let def = b[b.def_of::<tosa::ConstShapeOp>(v)?].typed::<tosa::ConstShapeOp>()?.clone();
            Const::try_from(&def.values).ok()?.ints().map(|i| Attribute::dense_i64(&i))
        };
        Some([shape(shapes[0])?, shape(shapes[1])?, shape(shapes[2])?])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CastKind {
    Int { width: u32, signedness: Signedness },
    F8E4M3FN,
    F8E5M2,
    BF16,
    F16,
    F32,
}

struct Semantics {
    max_exp: i32,
    min_exp: i32,
    precision: u32,
    nan: bool,
    inf: bool,
}

impl CastKind {
    fn of(t: &Type<'_>) -> Option<Self> {
        Some(match t {
            Type::Integer { width, signedness } => CastKind::Int { width: *width, signedness: *signedness },
            Type::Float(FloatKind::F8E4M3FN) => CastKind::F8E4M3FN,
            Type::Float(FloatKind::F8E5M2) => CastKind::F8E5M2,
            Type::Float(FloatKind::BF16) => CastKind::BF16,
            Type::Float(FloatKind::F16) => CastKind::F16,
            Type::Float(FloatKind::F32) => CastKind::F32,
            _ => return None,
        })
    }

    fn width(self) -> Option<u32> {
        if let CastKind::Int { width, .. } = self { Some(width) } else { None }
    }

    fn fp8(self) -> bool {
        matches!(self, CastKind::F8E4M3FN | CastKind::F8E5M2)
    }

    fn semantics(self) -> Option<Semantics> {
        let s = |max_exp, min_exp, precision, nan, inf| Some(Semantics { max_exp, min_exp, precision, nan, inf });
        match self {
            CastKind::Int { .. } => None,
            CastKind::F8E4M3FN => s(8, -6, 4, true, false),
            CastKind::F8E5M2 => s(15, -14, 3, true, true),
            CastKind::BF16 => s(127, -126, 8, true, true),
            CastKind::F16 => s(15, -14, 11, true, true),
            CastKind::F32 => s(127, -126, 24, true, true),
        }
    }

    fn allowed(self, out: CastKind) -> bool {
        use CastKind::*;
        let (iw, ow) = (self.width(), out.width());
        !matches!((self, out), (F8E5M2, F8E4M3FN) | (F8E4M3FN, F8E5M2) | (F16, BF16) | (BF16, F16))
            && !(self.fp8() && ow.is_some())
            && !(iw.is_some() && out.fp8())
            && !(matches!(iw, Some(8 | 16)) && ow == Some(64))
            && !(matches!(iw, Some(1 | 64)) && ow.is_none())
            && !(iw.is_none() && matches!(ow, Some(1 | 64)))
    }

    fn narrows_to(self, out: CastKind) -> bool {
        match (self, out) {
            (CastKind::Int { width: a, signedness: sa }, CastKind::Int { width: b, signedness: sb }) => sa != sb || a > b,
            _ => match (self.semantics(), out.semantics()) {
                (Some(i), Some(o)) => i.max_exp > o.max_exp || i.min_exp < o.min_exp || i.precision > o.precision || (i.nan && !o.nan) || (i.inf && !o.inf),
                _ => true,
            },
        }
    }
}

#[derive(Clone, Copy)]
enum TosaLevel {
    EightK,
    None,
}

impl TosaLevel {
    fn of(b: &Body<'_>, op: OpId) -> Option<Self> {
        let mut at = b.parent_op(op);
        while let Some(o) = at {
            if b.is_symbol_table(o)
                && let Some(Attribute::Extended { ext, .. }) = b[o].get("tosa.target_env")
            {
                let body = ext.body.as_deref().unwrap_or("");
                return Some(if body.contains("level = \"none\"") { TosaLevel::None } else { TosaLevel::EightK });
            }
            at = b.parent_op(o);
        }
        None
    }

    fn max_tensor_list_size(self) -> usize {
        match self {
            TosaLevel::EightK => 64,
            TosaLevel::None => 256,
        }
    }
}

fn const_shape<'a>(rw: &mut crate::Rewriter<'_, 'a>, shape: &[i64]) -> ValueId {
    let values = shape.iter().map(|d| Scalar::Int(ApInt::new(64, i128::from(if *d == i64::MIN { -1 } else { *d })))).collect();
    let n = shape.len() as i64;
    let tensor = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::Tensor, shape: Some(alloc::vec![Dim::Static(n)]), elem: Type::Index.into(), extras: Vec::new() }));
    let ty = Type::Extended(alloc::boxed::Box::new(mlirformat::Extended { name: "tosa.shape".into(), body: Some(alloc::format!("<{n}>").into()), params: Vec::new() }));
    let o = rw.emit(tosa::ConstShapeOp { values: Const { ty: tensor, values, elements: true }.into(), output: ty, ..Default::default() });
    rw.body[o].results[0]
}

impl TosaCanon {
    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: TosaFold) -> Fold<'a> {
        Tf { b, op, c }.fold(kind)
    }

    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        let k = Const::try_from(value).ok().filter(|k| k.elements)?;
        if matches!(ty, Type::Extended(e) if e.name == "tosa.shape") {
            return Some(alloc::boxed::Box::new(mlirformat::tosa::ConstShapeOp { values: k.into(), output: ty.clone(), ..Default::default() }));
        }
        Some(alloc::boxed::Box::new(mlirformat::tosa::ConstOp { values: k.into(), output: ty.clone(), ..Default::default() }))
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(ClampIsNoOp).add(ClampClampOptimization);
        set.add(ConcatOptimization).add(ConsecutiveConcatOptimization);
        set.add(NonNarrowingCastsOptimization).add(CancellingBlockScaledCastsOptimization);
        set.add(CancellingCastToFromBlockScaled);
        set.add(RowGatherToGather);
        set.add(RemoveBroadcastTileFromBinaryElementwise);
        set.add(FoldPadToConv2d).add(FoldPadToDepthwiseConv2d);
        set.add(AvgPool2dIsNoOp).add(AvgPool2dAdaptiveToAvgPool2d);
        set.add(MaxPool2dIsNoOp).add(FoldPadToMaxPool2d).add(MaxPool2dAdaptiveToMaxPool2d);
        set.add(ConcatSliceOptimization).add(PadSliceOptimization).add(SliceDynamicSizeCanonicalization);
        set.add(SelectOfLogicalNot);
        set.add(ConsolidateTransposeOptimization).add(TransposeIsReshape);
    }
}
