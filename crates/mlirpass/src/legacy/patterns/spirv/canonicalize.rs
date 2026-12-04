use alloc::vec::Vec;

use mlirformat::spirv_types::SpirvType;
use mlirformat::{ApInt, Attribute, Const, Scalar, Type};

use crate::{Body, Fold, Folded, OpId, Rewriter, ValueId};
use mlirformat::spirv;

/// The spirv ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum SpirvFold {
    Constant,
    IAdd,
    IMul,
    ISub,
    SDiv,
    UDiv,
    SMod,
    SRem,
    UMod,
    SNegate,
    Not,
    LogicalNot,
    LogicalAnd,
    LogicalOr,
    LogicalNotEqual,
    INotEqual,
    LogicalEqual,
    IEqual,
    SGreaterThan,
    SGreaterThanEqual,
    SLessThan,
    SLessThanEqual,
    UGreaterThan,
    UGreaterThanEqual,
    ULessThan,
    ULessThanEqual,
    Select,
    ShiftLeftLogical,
    ShiftRightArithmetic,
    ShiftRightLogical,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    Bitcast,
    CompositeExtract,
}

crate::patterns::canonicalize::op_folds!(implement_folds, Folder::fold_op;
    spirv::ConstantOp => SpirvFold::Constant,
    spirv::IAddOp => SpirvFold::IAdd,
    spirv::IMulOp => SpirvFold::IMul,
    spirv::ISubOp => SpirvFold::ISub,
    spirv::SDivOp => SpirvFold::SDiv,
    spirv::UDivOp => SpirvFold::UDiv,
    spirv::SModOp => SpirvFold::SMod,
    spirv::SRemOp => SpirvFold::SRem,
    spirv::UModOp => SpirvFold::UMod,
    spirv::SNegateOp => SpirvFold::SNegate,
    spirv::NotOp => SpirvFold::Not,
    spirv::LogicalNotOp => SpirvFold::LogicalNot,
    spirv::LogicalAndOp => SpirvFold::LogicalAnd,
    spirv::LogicalOrOp => SpirvFold::LogicalOr,
    spirv::LogicalNotEqualOp => SpirvFold::LogicalNotEqual,
    spirv::INotEqualOp => SpirvFold::INotEqual,
    spirv::LogicalEqualOp => SpirvFold::LogicalEqual,
    spirv::IEqualOp => SpirvFold::IEqual,
    spirv::SGreaterThanOp => SpirvFold::SGreaterThan,
    spirv::SGreaterThanEqualOp => SpirvFold::SGreaterThanEqual,
    spirv::SLessThanOp => SpirvFold::SLessThan,
    spirv::SLessThanEqualOp => SpirvFold::SLessThanEqual,
    spirv::UGreaterThanOp => SpirvFold::UGreaterThan,
    spirv::UGreaterThanEqualOp => SpirvFold::UGreaterThanEqual,
    spirv::ULessThanOp => SpirvFold::ULessThan,
    spirv::ULessThanEqualOp => SpirvFold::ULessThanEqual,
    spirv::SelectOp => SpirvFold::Select,
    spirv::ShiftLeftLogicalOp => SpirvFold::ShiftLeftLogical,
    spirv::ShiftRightArithmeticOp => SpirvFold::ShiftRightArithmetic,
    spirv::ShiftRightLogicalOp => SpirvFold::ShiftRightLogical,
    spirv::BitwiseAndOp => SpirvFold::BitwiseAnd,
    spirv::BitwiseOrOp => SpirvFold::BitwiseOr,
    spirv::BitwiseXorOp => SpirvFold::BitwiseXor,
    spirv::BitcastOp => SpirvFold::Bitcast,
    spirv::CompositeExtractOp => SpirvFold::CompositeExtract,
);

pub struct Folder<'x, 'a> {
    pub b: &'x mut Body<'a>,
    pub op: OpId,
    pub c: &'x [Option<Attribute<'a>>],
}

impl<'x, 'a> Folder<'x, 'a> {
    fn v(&self, i: usize) -> ValueId {
        self.b[self.op].operands()[i]
    }

    fn ty(&self) -> Type<'a> {
        self.b[self.b[self.op].results[0]].ty.clone()
    }

    fn cst(&self, i: usize) -> Option<Const<'a>> {
        match self.c.get(i)?.as_ref()? {
            Attribute::Bool(v) => Some(Const::int(ApInt::new(1, i128::from(*v)), Type::I1)),
            a => Const::try_from(a).ok(),
        }
    }

    fn int(&self, i: usize) -> Option<ApInt> {
        let c = self.cst(i)?;
        if !c.is_splat() && c.values.len() != 1 {
            return None;
        }
        c.at(0).int()
    }

    fn value(&self, i: usize) -> Fold<'a> {
        Fold::Results(alloc::vec![Folded::Value(self.v(i))])
    }

    fn attr(a: Attribute<'a>) -> Fold<'a> {
        Fold::Results(alloc::vec![Folded::Attr(a)])
    }

    fn splat(&self, f: impl Fn(&Type<'a>) -> ApInt) -> Fold<'a> {
        let ty = self.ty();
        if ty == Type::I1 {
            return Self::attr(Attribute::Bool(!f(&ty).is_zero()));
        }
        match &ty {
            Type::Shaped(s) => Self::attr(Const::splat(Scalar::Int(f(&s.elem)), ty.clone()).into()),
            t => Self::attr(Attribute::integer(f(t).signed(), t.clone())),
        }
    }

    fn zero(&self) -> Fold<'a> {
        self.splat(|t| ApInt::new(t.bit_width().unwrap_or(32), 0))
    }

    fn bool_(&self, v: bool) -> Fold<'a> {
        self.splat(|_| ApInt::new(1, i128::from(v)))
    }

    fn binary(&self, result_bool: bool, f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> Fold<'a> {
        if let Some(p) = self.poison() {
            return p;
        }
        let (Some(a), Some(b)) = (self.cst(0), self.cst(1)) else { return Fold::Failed };
        let n = a.values.len().max(b.values.len());
        let mut out = Vec::new();
        for i in 0..n {
            let (Some(x), Some(y)) = (a.at(i).int(), b.at(i).int()) else { return Fold::Failed };
            let Some(r) = f(x, y) else { return Fold::Failed };
            out.push(Scalar::Int(r));
        }
        self.result(out, result_bool, a.elements || b.elements)
    }

    fn poison(&self) -> Option<Fold<'a>> {
        self.c.iter().flatten().find(|a| a.is_poison()).map(|a| Self::attr(a.clone()))
    }

    fn unary(&self, f: impl Fn(ApInt) -> ApInt) -> Fold<'a> {
        if let Some(p) = self.poison() {
            return p;
        }
        let Some(a) = self.cst(0) else { return Fold::Failed };
        let mut out = Vec::new();
        for i in 0..a.values.len() {
            let Some(x) = a.at(i).int() else { return Fold::Failed };
            out.push(Scalar::Int(f(x)));
        }
        self.result(out, false, a.elements)
    }

    fn result(&self, values: Vec<Scalar>, _bool: bool, elements: bool) -> Fold<'a> {
        let ty = self.ty();
        if ty == Type::I1 {
            return Self::attr(Attribute::Bool(matches!(values[0], Scalar::Int(i) if !i.is_zero())));
        }
        Self::attr(Const { ty, values, elements }.into())
    }

    fn cmp(&self, same: bool, f: impl Fn(ApInt, ApInt) -> bool) -> Fold<'a> {
        if self.v(0) == self.v(1) {
            return self.bool_(same);
        }
        self.binary(true, |a, b| Some(ApInt::new(1, i128::from(f(a, b)))))
    }

    fn shift(&self, f: impl Fn(ApInt, u32) -> ApInt) -> Fold<'a> {
        if self.int(1).is_some_and(ApInt::is_zero) {
            return self.value(0);
        }
        self.binary(false, |a, b| (b.bits() < u128::from(a.width)).then(|| f(a, b.bits() as u32)))
    }

    fn fold_op(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: SpirvFold) -> Fold<'a> {
        Folder { b, op, c }.fold(kind)
    }

    fn fold(&mut self, kind: SpirvFold) -> Fold<'a> {
        let one = |i: Option<ApInt>| i.is_some_and(|x| x.bits() == 1 || (x.width == 1 && x.bits() == 1));
        let zero = |i: Option<ApInt>| i.is_some_and(ApInt::is_zero);
        let w = |a: &ApInt| a.width;
        match kind {
            SpirvFold::Constant => self.b[self.op].get("value").map_or(Fold::Failed, Self::attr),
            SpirvFold::IAdd if zero(self.int(1)) => self.value(0),
            SpirvFold::IAdd => self.binary(false, |a, b| Some(ApInt::new(w(&a), a.signed().wrapping_add(b.signed())))),
            SpirvFold::IMul if zero(self.int(1)) => self.value(1),
            SpirvFold::IMul if one(self.int(1)) => self.value(0),
            SpirvFold::IMul => self.binary(false, |a, b| Some(ApInt::from_bits(w(&a), a.bits().wrapping_mul(b.bits())))),
            SpirvFold::ISub if self.v(0) == self.v(1) => self.zero(),
            SpirvFold::ISub => self.binary(false, |a, b| Some(ApInt::new(w(&a), a.signed().wrapping_sub(b.signed())))),
            SpirvFold::SDiv | SpirvFold::UDiv if one(self.int(1)) => self.value(0),
            SpirvFold::SDiv => self.binary(false, |a, b| (!b.is_zero() && !(a == ApInt::signed_min(w(&a)) && b.signed() == -1)).then(|| ApInt::new(w(&a), a.signed() / b.signed()))),
            SpirvFold::UDiv => self.binary(false, |a, b| (!b.is_zero()).then(|| ApInt::from_bits(w(&a), a.bits() / b.bits()))),
            SpirvFold::SMod | SpirvFold::SRem | SpirvFold::UMod if one(self.int(1)) => self.zero(),
            SpirvFold::SRem => self.binary(false, |a, b| (!b.is_zero() && !(a == ApInt::signed_min(w(&a)) && b.signed() == -1)).then(|| ApInt::new(w(&a), a.signed() % b.signed()))),
            SpirvFold::SMod => self.binary(false, |a, b| {
                if b.is_zero() || (a == ApInt::signed_min(w(&a)) && b.signed() == -1) {
                    return None;
                }
                let c = a.signed().unsigned_abs() % b.signed().unsigned_abs();
                let c = c as i128;
                let r = if c == 0 {
                    0
                } else if b.signed() < 0 {
                    if a.signed() < 0 { -c } else { b.signed() + c }
                } else if a.signed() < 0 {
                    b.signed() - c
                } else {
                    c
                };
                Some(ApInt::new(w(&a), r))
            }),
            SpirvFold::UMod => self.binary(false, |a, b| (!b.is_zero()).then(|| ApInt::from_bits(w(&a), a.bits() % b.bits()))),
            SpirvFold::SNegate | SpirvFold::Not | SpirvFold::LogicalNot if self.involution_of(kind) => {
                let d = self.b.def_op(self.v(0)).expect("defined");
                Fold::Results(alloc::vec![Folded::Value(self.b[d].operands()[0])])
            }
            SpirvFold::SNegate => self.unary(|a| ApInt::new(a.width, a.signed().wrapping_neg())),
            SpirvFold::Not => self.unary(|a| ApInt::from_bits(a.width, !a.bits())),
            SpirvFold::LogicalNot => self.unary(|a| ApInt::new(1, i128::from(a.is_zero()))),
            SpirvFold::LogicalAnd => match self.int(1) {
                Some(b) if !b.is_zero() => self.value(0),
                Some(_) => self.c[1].clone().map_or(Fold::Failed, Self::attr),
                None => Fold::Failed,
            },
            SpirvFold::LogicalOr => match self.int(1) {
                Some(b) if !b.is_zero() => self.c[1].clone().map_or(Fold::Failed, Self::attr),
                Some(_) => self.value(0),
                None => Fold::Failed,
            },
            SpirvFold::LogicalNotEqual if self.int(1).is_some_and(ApInt::is_zero) => self.value(0),
            SpirvFold::LogicalNotEqual | SpirvFold::INotEqual => self.cmp(false, |a, b| a != b),
            SpirvFold::LogicalEqual | SpirvFold::IEqual => self.cmp(true, |a, b| a == b),
            SpirvFold::SGreaterThan => self.cmp(false, |a, b| a.signed() > b.signed()),
            SpirvFold::SGreaterThanEqual => self.cmp(true, |a, b| a.signed() >= b.signed()),
            SpirvFold::SLessThan => self.cmp(false, |a, b| a.signed() < b.signed()),
            SpirvFold::SLessThanEqual => self.cmp(true, |a, b| a.signed() <= b.signed()),
            SpirvFold::UGreaterThan => self.cmp(false, |a, b| a.bits() > b.bits()),
            SpirvFold::UGreaterThanEqual => self.cmp(true, |a, b| a.bits() >= b.bits()),
            SpirvFold::ULessThan => self.cmp(false, |a, b| a.bits() < b.bits()),
            SpirvFold::ULessThanEqual => self.cmp(true, |a, b| a.bits() <= b.bits()),
            SpirvFold::Select if self.v(1) == self.v(2) => self.value(1),
            SpirvFold::Select => match self.int(0) {
                Some(c) => self.value(if c.is_zero() { 2 } else { 1 }),
                None => self.select_elements(),
            },
            SpirvFold::ShiftLeftLogical => self.shift(|a, s| ApInt::from_bits(a.width, a.bits() << s)),
            SpirvFold::ShiftRightArithmetic => self.shift(|a, s| ApInt::new(a.width, a.signed() >> s)),
            SpirvFold::ShiftRightLogical => self.shift(|a, s| ApInt::from_bits(a.width, a.bits() >> s)),
            SpirvFold::BitwiseAnd | SpirvFold::BitwiseOr if self.v(0) == self.v(1) => self.value(0),
            SpirvFold::BitwiseAnd => match self.int(1) {
                Some(m) if m.is_zero() => self.value(1),
                Some(m) if m.bits() == ApInt::all_ones(m.width).bits() => self.value(0),
                Some(m) if self.b.def_op(self.v(0)).is_some_and(|d| self.b[d].is::<spirv::UConvertOp>() && {
                    let bits = self.b[self.b[d].operands()[0]].ty.element_type().bit_width().unwrap_or(0);
                    bits < 128 && m.bits() & ((1u128 << bits) - 1) == (1u128 << bits) - 1
                }) => self.value(0),
                _ => self.binary(false, |a, b| Some(ApInt::from_bits(a.width, a.bits() & b.bits()))),
            },
            SpirvFold::BitwiseOr => match self.int(1) {
                Some(m) if m.is_zero() => self.value(0),
                Some(m) if m.bits() == ApInt::all_ones(m.width).bits() => self.value(1),
                _ => self.binary(false, |a, b| Some(ApInt::from_bits(a.width, a.bits() | b.bits()))),
            },
            SpirvFold::BitwiseXor if zero(self.int(1)) => self.value(0),
            SpirvFold::BitwiseXor if self.v(0) == self.v(1) => self.zero(),
            SpirvFold::BitwiseXor => self.binary(false, |a, b| Some(ApInt::from_bits(a.width, a.bits() ^ b.bits()))),
            SpirvFold::Bitcast if self.b[self.v(0)].ty == self.ty() => self.value(0),
            SpirvFold::Bitcast => self.bitcast_chain(),
            SpirvFold::CompositeExtract => self.composite_extract(),
        }
    }
}

impl<'a> Folder<'_, 'a> {
    /// Whether operand 0 is defined by an op of `kind` (an involution: negate or not)
    fn involution_of(&self, kind: SpirvFold) -> bool {
        let v = self.v(0);
        match kind {
            SpirvFold::SNegate => self.b.def_of::<spirv::SNegateOp>(v).is_some(),
            SpirvFold::Not => self.b.def_of::<spirv::NotOp>(v).is_some(),
            SpirvFold::LogicalNot => self.b.def_of::<spirv::LogicalNotOp>(v).is_some(),
            _ => false,
        }
    }

    fn select_elements(&self) -> Fold<'a> {
        let (Some(c), Some(t), Some(f)) = (self.cst(0), self.cst(1), self.cst(2)) else { return Fold::Failed };
        if !(c.elements && t.elements && f.elements) {
            return Fold::Failed;
        }
        let Some(n) = t.ty.element_count() else { return Fold::Failed };
        let mut values = Vec::with_capacity(n);
        for i in 0..n {
            let Some(cond) = c.at(i).int() else { return Fold::Failed };
            values.push(if cond.is_zero() { f.at(i) } else { t.at(i) });
        }
        if values.windows(2).all(|w| w[0] == w[1]) {
            values.truncate(1);
        }
        Self::attr(Const { ty: t.ty.clone(), values, elements: true }.into())
    }

    fn bitcast_chain(&mut self) -> Fold<'a> {
        let Some(prev) = self.b.def_op(self.v(0)).filter(|d| self.b[*d].is::<spirv::BitcastOp>()) else { return Fold::Failed };
        let input = self.b[prev].operands()[0];
        if self.b[input].ty == self.ty() {
            return Fold::Results(alloc::vec![Folded::Value(input)]);
        }
        self.b.set_operand(self.op, 0, input);
        Fold::InPlace
    }

    fn composite_extract(&self) -> Fold<'a> {
        let Some(Attribute::Array(idx)) = self.b[self.op].get("indices") else { return Fold::Failed };
        let idx: Vec<i64> = idx.iter().filter_map(|a| Const::try_from(a).ok()?.as_int().map(|i| i.signed() as i64)).collect();
        let mut composite = self.v(0);
        while let Some(ins) = self.b.def_op(composite).filter(|d| self.b[*d].is::<spirv::CompositeInsertOp>()) {
            if self.b[ins].get("indices") == self.b[self.op].get("indices") {
                return Fold::Results(alloc::vec![Folded::Value(self.b[ins].operands()[0])]);
            }
            composite = self.b[ins].operands()[1];
        }
        if let Some(cons) = self.b.def_op(composite).filter(|d| self.b[*d].is::<spirv::CompositeConstructOp>())
            && let [i] = idx[..]
        {
            let parts = &self.b[cons].operands();
            let ty = &self.b[self.b[cons].results[0]].ty;
            let n = match SpirvType::try_from(ty) {
                Ok(SpirvType::Array { len, .. }) => Some(len as usize),
                Ok(SpirvType::Struct { members: Some(ms), .. }) => Some(ms.len()),
                Ok(_) => None,
                Err(()) => ty.element_count(),
            };
            if n == Some(parts.len()) && (i as usize) < parts.len() {
                return Fold::Results(alloc::vec![Folded::Value(parts[i as usize])]);
            }
        }
        match self.c.first().cloned().flatten().and_then(|a| Self::element(a, &idx)) {
            Some(a) => Self::attr(a),
            None => Fold::Failed,
        }
    }

    fn element(composite: Attribute<'a>, idx: &[i64]) -> Option<Attribute<'a>> {
        let Some((&i, rest)) = idx.split_first() else { return Some(composite) };
        match composite {
            Attribute::Array(es) => Self::element(es.get(i as usize)?.clone(), rest),
            a => {
                let c = Const::try_from(&a).ok()?;
                if !c.elements || !rest.is_empty() {
                    return None;
                }
                let elem = c.ty.element_type().clone();
                Some(match c.at(i as usize) {
                    Scalar::Int(v) if elem == Type::I1 => Attribute::Bool(!v.is_zero()),
                    v => Const::scalar(v, elem).into(),
                })
            }
        }
    }
}

fn constant<'a>(b: &Body<'a>, v: ValueId) -> Option<Const<'a>> {
    match b.constant_of(v)? {
        Attribute::Bool(x) => Some(Const::int(ApInt::new(1, i128::from(x)), Type::I1)),
        a => Const::try_from(&a).ok(),
    }
}

fn is_int(b: &Body<'_>, v: ValueId, want: i128) -> bool {
    constant(b, v).is_some_and(|c| c.is_splat() && c.at(0).int().is_some_and(|i| i.signed() == want || (want == 1 && i.bits() == 1)))
}

fn fold_binary<'a>(a: &Const<'a>, b: &Const<'a>, ty: &Type<'a>, f: impl Fn(ApInt, ApInt) -> ApInt) -> Option<Attribute<'a>> {
    let n = a.values.len().max(b.values.len());
    let values = (0..n).map(|i| Some(Scalar::Int(f(a.at(i).int()?, b.at(i).int()?)))).collect::<Option<Vec<_>>>()?;
    Some(Const { ty: ty.clone(), values, elements: a.elements || b.elements }.into())
}

fn construct<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, parts: &[ValueId]) {
    let ty = rw.body[rw.body[op].results[0]].ty.clone();
    { let o_: &[ValueId] = parts; rw.replace_by(op, spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
}

fn constant_pair<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, first: Attribute<'a>, second: Attribute<'a>) {
    let ty = rw.body[rw.body[op].results[0]].ty.clone();
    rw.replace_by(op, spirv::ConstantOp::new(Attribute::Array(alloc::vec![first, second]), ty));
}

fn extended_binary(rw: &mut Rewriter<'_, '_>, op: OpId, sub: bool) -> bool {
    let (lhs, rhs) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
    if is_int(rw.body, rhs, 0) {
        construct(rw, op, &if sub { [lhs, rhs] } else { [rhs, lhs] });
        return true;
    }
    let (Some(a), Some(b)) = (constant(rw.body, lhs), constant(rw.body, rhs)) else { return false };
    let ct = rw.body[lhs].ty.clone();
    let Some(low) = fold_binary(&a, &b, &ct, |x, y| if sub { x.sub(y) } else { x.add(y) }) else { return false };
    let wrap = fold_binary(&a, &b, &ct, |x, y| {
        let wrapped = if sub { x.unsigned() < y.unsigned() } else { x.add(y).unsigned() < x.unsigned() };
        ApInt::new(x.width, i128::from(wrapped))
    });
    let Some(wrap) = wrap else { return false };
    constant_pair(rw, op, low, wrap);
    true
}

fn mul_extended(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool) -> bool {
    rw.set_before(op);
    let (lhs, rhs) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
    let ct = rw.body[lhs].ty.clone();
    if is_int(rw.body, rhs, 0) {
        let zero = match &ct {
            Type::Shaped(s) => Const::splat(Scalar::Int(ApInt::zero(s.elem.bit_width().unwrap_or(32))), ct.clone()).into(),
            t => Attribute::integer(0, t.clone()),
        };
        let z = rw.emit(spirv::ConstantOp::new(zero, ct.clone()));
        let z = rw.body[z].results[0];
        construct(rw, op, &[z, z]);
        return true;
    }
    let (Some(a), Some(b)) = (constant(rw.body, lhs), constant(rw.body, rhs)) else { return false };
    let Some(low) = fold_binary(&a, &b, &ct, |x, y| x.mul(y)) else { return false };
    let high = fold_binary(&a, &b, &ct, |x, y| {
        let w = x.width;
        if signed { ApInt::new(w, (x.signed() * y.signed()) >> w) } else { ApInt::from_bits(w, (x.unsigned() * y.unsigned()) >> w) }
    });
    let Some(high) = high else { return false };
    constant_pair(rw, op, low, high);
    true
}

/// The equality comparisons `spirv.LogicalNot` of one negates
#[derive(Clone, Copy)]
enum Eq {
    IEqual,
    INotEqual,
    LogicalEqual,
    LogicalNotEqual,
}

impl Eq {
    fn def(self, b: &Body<'_>, v: ValueId) -> Option<OpId> {
        match self {
            Eq::IEqual => b.def_of::<spirv::IEqualOp>(v),
            Eq::INotEqual => b.def_of::<spirv::INotEqualOp>(v),
            Eq::LogicalEqual => b.def_of::<spirv::LogicalEqualOp>(v),
            Eq::LogicalNotEqual => b.def_of::<spirv::LogicalNotEqualOp>(v),
        }
    }

    fn op<'a>(self, l: ValueId, r: ValueId, lt: Type<'a>, ty: Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        use alloc::boxed::Box;
        match self {
            Eq::IEqual => Box::new(spirv::IEqualOp { operand1: l, operand2: r, operand1_ty: lt, result: ty, ..Default::default() }),
            Eq::INotEqual => Box::new(spirv::INotEqualOp { operand1: l, operand2: r, operand1_ty: lt, result: ty, ..Default::default() }),
            Eq::LogicalEqual => Box::new(spirv::LogicalEqualOp { operand1: l, operand2: r, operand1_ty: lt, result: ty, ..Default::default() }),
            Eq::LogicalNotEqual => Box::new(spirv::LogicalNotEqualOp { operand1: l, operand2: r, operand1_ty: lt, result: ty, ..Default::default() }),
        }
    }
}

fn negate_compare(rw: &mut Rewriter<'_, '_>, op: OpId, from: Eq, to: Eq) -> bool {
    let Some(cmp) = from.def(rw.body, rw.body[op].operands()[0]) else { return false };
    let ops = rw.body[cmp].operands();
    let ty = rw.body[rw.body[op].results[0]].ty.clone();
    let lt = rw.body[ops[0]].ty.clone();
    rw.replace_box(op, to.op(ops[0], ops[1], lt, ty));
    true
}

fn clamp(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    type Find = for<'b> fn(&Body<'b>, ValueId) -> Option<OpId>;
    #[derive(Clone, Copy)]
    enum Clamp {
        F,
        S,
        U,
    }
    let pairs: [(Find, Clamp); 6] = [
        (|b, v| b.def_of::<spirv::FOrdLessThanOp>(v), Clamp::F),
        (|b, v| b.def_of::<spirv::FOrdLessThanEqualOp>(v), Clamp::F),
        (|b, v| b.def_of::<spirv::SLessThanOp>(v), Clamp::S),
        (|b, v| b.def_of::<spirv::SLessThanEqualOp>(v), Clamp::S),
        (|b, v| b.def_of::<spirv::ULessThanOp>(v), Clamp::U),
        (|b, v| b.def_of::<spirv::ULessThanEqualOp>(v), Clamp::U),
    ];
    let b = &*rw.body;
    let select = |v: ValueId| b.def_of::<spirv::SelectOp>(v);
    let [c, t, f] = b[op].operands()[..] else { return false };
    let found = pairs.iter().find_map(|(cmp, clamp)| {
        let outer = cmp(b, c)?;
        let [l, r] = b[outer].operands()[..] else { return None };
        let first = (|| {
            let inner = select(l)?;
            let [ic, it, if_] = b[inner].operands()[..] else { return None };
            let icmp = cmp(b, ic)?;
            let [min, input] = b[icmp].operands()[..] else { return None };
            (it == input && if_ == min && r == f && t == l).then_some([input, min, f])
        })();
        let second = || {
            let inner = select(f)?;
            let [ic, it, if_] = b[inner].operands()[..] else { return None };
            let icmp = cmp(b, ic)?;
            let [input, min] = b[icmp].operands()[..] else { return None };
            (l == t && r == input && it == min && if_ == input).then_some([input, min, t])
        };
        Some((*clamp, first.or_else(second)?))
    });
    let Some((clamp, [x, y, z])) = found else { return false };
    let ty = rw.body[rw.body[op].results[0]].ty.clone();
    match clamp {
        Clamp::F => rw.replace_by(op, spirv::GLFClampOp { x, y, z, result: ty, ..Default::default() }),
        Clamp::S => rw.replace_by(op, spirv::GLSClampOp { x, y, z, result: ty, ..Default::default() }),
        Clamp::U => rw.replace_by(op, spirv::GLUClampOp { x, y, z, result: ty, ..Default::default() }),
    };
    true
}

pub struct SpirvCanon;

#[crate::patterns]
impl SpirvCanon {
    #[rewrite(spirv::AccessChainOp)]
    fn combine_chained_access_chain<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::AccessChainOp<'a>) -> bool {
        let Some(parent) = rw.body.def_op(rw.body[op].operands()[0]).filter(|d| rw.body[*d].is::<spirv::AccessChainOp>()) else { return false };
        let mut ops = rw.body[parent].operands();
        ops.extend_from_slice(&rw.body[op].operands()[1..]);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, spirv::AccessChainOp { base_ptr: o_[0], indices: o_[1..].to_vec(), base_ptr_ty: rw.body[o_[0]].ty.clone(), indices_ty: rw.body.types(&o_[1..]), component_ptr: ty, ..Default::default() }) };
        true
    }

    #[rewrite(spirv::IAddCarryOp)]
    fn i_add_carry_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::IAddCarryOp<'a>) -> bool {
        extended_binary(rw, op, false)
    }

    #[rewrite(spirv::ISubBorrowOp)]
    fn i_sub_borrow_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::ISubBorrowOp<'a>) -> bool {
        extended_binary(rw, op, true)
    }

    #[rewrite(spirv::SMulExtendedOp)]
    fn s_mul_extended_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SMulExtendedOp<'a>) -> bool {
        mul_extended(rw, op, true)
    }

    #[rewrite(spirv::UMulExtendedOp)]
    fn u_mul_extended_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UMulExtendedOp<'a>) -> bool {
        mul_extended(rw, op, false)
    }

    #[rewrite(spirv::UMulExtendedOp)]
    fn u_mul_extended_op_x_one<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UMulExtendedOp<'a>) -> bool {
        let (lhs, rhs) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
        if !is_int(rw.body, rhs, 1) {
            return false;
        }
        rw.set_before(op);
        let ct = rw.body[lhs].ty.clone();
        let zero = match &ct {
            Type::Shaped(s) => Const::splat(Scalar::Int(ApInt::zero(s.elem.bit_width().unwrap_or(32))), ct.clone()).into(),
            t => Attribute::integer(0, t.clone()),
        };
        let z = rw.emit(spirv::ConstantOp::new(zero, ct.clone()));
        let z = rw.body[z].results[0];
        construct(rw, op, &[lhs, z]);
        true
    }

    #[rewrite(spirv::UModOp)]
    fn u_mod_simplification<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UModOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(prev) = b.def_op(b[op].operands()[0]).filter(|d| b[*d].is::<spirv::UModOp>()) else { return false };
        let (Some(p), Some(c)) = (constant(b, b[prev].operands()[1]), constant(b, b[op].operands()[1])) else { return false };
        let n = p.values.len().max(c.values.len());
        if !(0..n).all(|i| matches!((p.at(i).int(), c.at(i).int()), (Some(x), Some(y)) if x.urem(y).is_some_and(ApInt::is_zero))) {
            return false;
        }
        let ops = [b[prev].operands()[0], b[op].operands()[1]];
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, spirv::UModOp { operand1: ops[0], operand2: ops[1], result: ty, ..Default::default() });
        true
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_i_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::IEqual, Eq::INotEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_i_not_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::INotEqual, Eq::IEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_logical_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::LogicalEqual, Eq::LogicalNotEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_logical_not_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::LogicalNotEqual, Eq::LogicalEqual)
    }

    #[rewrite(spirv::SelectOp, benefit = 4)]
    fn convert_comparison_into_clamp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SelectOp<'a>) -> bool {
        clamp(rw, op)
    }

    #[rewrite(spirv::SelectionOp)]
    fn convert_selection_op_to_select<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SelectionOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(&region) = b[op].regions().first() else { return false };
        let blocks = &b[region].blocks;
        if blocks.len() != 4 {
            return false;
        }
        let (header, merge) = (blocks[0], blocks[3]);
        let [br] = b.block_ops(header)[..] else { return false };
        if !b[br].is::<spirv::BranchConditionalOp>() {
            return false;
        }
        let [tb, fb] = b[br].successors()[..] else { return false };
        let arm = |blk: crate::BlockId| {
            let [store, jump] = b.block_ops(blk)[..] else { return None };
            (b[store].is::<spirv::StoreOp>() && b[jump].is::<spirv::BranchOp>() && b[jump].successors().first() == Some(&merge)).then_some(store)
        };
        let (Some(ts), Some(fs)) = (arm(tb), arm(fb)) else { return false };
        let (ptr, tv, fv) = (b[ts].operands()[0], b[ts].operands()[1], b[fs].operands()[1]);
        let ty = b[tv].ty.clone();
        let scalar_or_vector = matches!(&ty, Type::Integer { .. } | Type::Float(_)) || matches!(&ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector);
        if ptr != b[fs].operands()[0] || b[ts].all_attrs() != b[fs].all_attrs() || !scalar_or_vector {
            return false;
        }
        let Some(store) = b[ts].typed::<spirv::StoreOp>().cloned() else { return false };
        let cond = b[br].operands()[0];
        rw.set_before(op);
        let sel = rw.emit(spirv::SelectOp { condition: cond, true_value: tv, false_value: fv, condition_ty: rw.body[cond].ty.clone(), result: ty.clone(), ..Default::default() });
        let sel = rw.body[sel].results[0];
        rw.emit(spirv::StoreOp { value: sel, value_ty: ty, ..store });
        rw.erase_op(op);
        true
    }
}

impl SpirvCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(CombineChainedAccessChain);
        set.add(IAddCarryFold).add(ISubBorrowFold);
        set.add(SMulExtendedFold);
        set.add(UMulExtendedFold);
        set.add(UMulExtendedOpXOne);
        set.add(UModSimplification);
        set.add(ConvertLogicalNotOfIEqual);
        set.add(ConvertLogicalNotOfINotEqual);
        set.add(ConvertLogicalNotOfLogicalEqual);
        set.add(ConvertLogicalNotOfLogicalNotEqual);
        set.add(ConvertSelectionOpToSelect);
    }

    pub fn gl_patterns(set: &mut crate::PatternSet) {
        set.add(ConvertComparisonIntoClamp);
    }

    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        if value.is_poison() {
            return Some(alloc::boxed::Box::new(mlirformat::ub::PoisonOp { value: Some(value.clone()), result: ty.clone(), ..Default::default() }));
        }
        Some(alloc::boxed::Box::new(spirv::ConstantOp::new(value.clone(), ty.clone())))
    }
}
