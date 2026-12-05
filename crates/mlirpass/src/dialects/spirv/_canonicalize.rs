//! What spirv's folds and canonicalization patterns share (upstream `SPIRVCanonicalization.cpp`):
//! the fold of each op (by kind), the extended-arithmetic and comparison rewrites, its constants

use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, OpId, OperationState, Registry, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{spirv, ub};

use crate::rewrite::{FoldResult, Folded, Materialize, Operands, Rewriter};

/// What spirv's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait SpirvRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<spirv::ConstantOp<'a>>
    + Contains<spirv::IAddOp<'a>>
    + Contains<spirv::IMulOp<'a>>
    + Contains<spirv::ISubOp<'a>>
    + Contains<spirv::SDivOp<'a>>
    + Contains<spirv::UDivOp<'a>>
    + Contains<spirv::SModOp<'a>>
    + Contains<spirv::SRemOp<'a>>
    + Contains<spirv::UModOp<'a>>
    + Contains<spirv::SNegateOp<'a>>
    + Contains<spirv::NotOp<'a>>
    + Contains<spirv::LogicalNotOp<'a>>
    + Contains<spirv::LogicalAndOp<'a>>
    + Contains<spirv::LogicalOrOp<'a>>
    + Contains<spirv::LogicalNotEqualOp<'a>>
    + Contains<spirv::INotEqualOp<'a>>
    + Contains<spirv::LogicalEqualOp<'a>>
    + Contains<spirv::IEqualOp<'a>>
    + Contains<spirv::SGreaterThanOp<'a>>
    + Contains<spirv::SGreaterThanEqualOp<'a>>
    + Contains<spirv::SLessThanOp<'a>>
    + Contains<spirv::SLessThanEqualOp<'a>>
    + Contains<spirv::UGreaterThanOp<'a>>
    + Contains<spirv::UGreaterThanEqualOp<'a>>
    + Contains<spirv::ULessThanOp<'a>>
    + Contains<spirv::ULessThanEqualOp<'a>>
    + Contains<spirv::SelectOp<'a>>
    + Contains<spirv::ShiftLeftLogicalOp<'a>>
    + Contains<spirv::ShiftRightArithmeticOp<'a>>
    + Contains<spirv::ShiftRightLogicalOp<'a>>
    + Contains<spirv::BitwiseAndOp<'a>>
    + Contains<spirv::BitwiseOrOp<'a>>
    + Contains<spirv::BitwiseXorOp<'a>>
    + Contains<spirv::BitcastOp<'a>>
    + Contains<spirv::CompositeExtractOp<'a>>
    + Contains<spirv::CompositeInsertOp<'a>>
    + Contains<spirv::CompositeConstructOp<'a>>
    + Contains<spirv::UConvertOp<'a>>
    + Contains<spirv::AccessChainOp<'a>>
    + Contains<spirv::IAddCarryOp<'a>>
    + Contains<spirv::ISubBorrowOp<'a>>
    + Contains<spirv::SMulExtendedOp<'a>>
    + Contains<spirv::UMulExtendedOp<'a>>
    + Contains<spirv::SelectionOp<'a>>
    + Contains<spirv::BranchConditionalOp<'a>>
    + Contains<spirv::BranchOp<'a>>
    + Contains<spirv::StoreOp<'a>>
    + Contains<spirv::FOrdLessThanOp<'a>>
    + Contains<spirv::FOrdLessThanEqualOp<'a>>
    + Contains<spirv::GLFClampOp<'a>>
    + Contains<spirv::GLSClampOp<'a>>
    + Contains<spirv::GLUClampOp<'a>>
    + Contains<ub::PoisonOp<'a>>
{
}

impl<'a, O> SpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<spirv::ConstantOp<'a>>
        + Contains<spirv::IAddOp<'a>>
        + Contains<spirv::IMulOp<'a>>
        + Contains<spirv::ISubOp<'a>>
        + Contains<spirv::SDivOp<'a>>
        + Contains<spirv::UDivOp<'a>>
        + Contains<spirv::SModOp<'a>>
        + Contains<spirv::SRemOp<'a>>
        + Contains<spirv::UModOp<'a>>
        + Contains<spirv::SNegateOp<'a>>
        + Contains<spirv::NotOp<'a>>
        + Contains<spirv::LogicalNotOp<'a>>
        + Contains<spirv::LogicalAndOp<'a>>
        + Contains<spirv::LogicalOrOp<'a>>
        + Contains<spirv::LogicalNotEqualOp<'a>>
        + Contains<spirv::INotEqualOp<'a>>
        + Contains<spirv::LogicalEqualOp<'a>>
        + Contains<spirv::IEqualOp<'a>>
        + Contains<spirv::SGreaterThanOp<'a>>
        + Contains<spirv::SGreaterThanEqualOp<'a>>
        + Contains<spirv::SLessThanOp<'a>>
        + Contains<spirv::SLessThanEqualOp<'a>>
        + Contains<spirv::UGreaterThanOp<'a>>
        + Contains<spirv::UGreaterThanEqualOp<'a>>
        + Contains<spirv::ULessThanOp<'a>>
        + Contains<spirv::ULessThanEqualOp<'a>>
        + Contains<spirv::SelectOp<'a>>
        + Contains<spirv::ShiftLeftLogicalOp<'a>>
        + Contains<spirv::ShiftRightArithmeticOp<'a>>
        + Contains<spirv::ShiftRightLogicalOp<'a>>
        + Contains<spirv::BitwiseAndOp<'a>>
        + Contains<spirv::BitwiseOrOp<'a>>
        + Contains<spirv::BitwiseXorOp<'a>>
        + Contains<spirv::BitcastOp<'a>>
        + Contains<spirv::CompositeExtractOp<'a>>
        + Contains<spirv::CompositeInsertOp<'a>>
        + Contains<spirv::CompositeConstructOp<'a>>
        + Contains<spirv::UConvertOp<'a>>
        + Contains<spirv::AccessChainOp<'a>>
        + Contains<spirv::IAddCarryOp<'a>>
        + Contains<spirv::ISubBorrowOp<'a>>
        + Contains<spirv::SMulExtendedOp<'a>>
        + Contains<spirv::UMulExtendedOp<'a>>
        + Contains<spirv::SelectionOp<'a>>
        + Contains<spirv::BranchConditionalOp<'a>>
        + Contains<spirv::BranchOp<'a>>
        + Contains<spirv::StoreOp<'a>>
        + Contains<spirv::FOrdLessThanOp<'a>>
        + Contains<spirv::FOrdLessThanEqualOp<'a>>
        + Contains<spirv::GLFClampOp<'a>>
        + Contains<spirv::GLSClampOp<'a>>
        + Contains<spirv::GLUClampOp<'a>>
        + Contains<ub::PoisonOp<'a>>
{
}

/// The spirv ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SpirvFold {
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

pub(super) struct Folder<'b, 'a, O> {
    pub(super) b: &'b mut SSA<'a, O>,
    pub(super) op: OpId,
    pub(super) c: Operands<'b, 'a>,
}

impl<'a, O: SpirvRegistry<'a>> Folder<'_, 'a, O> {
    fn v(&self, i: usize) -> ValueId {
        self.b.operand(self.op, i)
    }

    fn ty(&self) -> Type<'a> {
        self.b.value_type(self.b.result(self.op, 0)).clone()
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

    fn value(&self, i: usize) -> FoldResult<'a> {
        FoldResult::Results(alloc::vec![Folded::Value(self.v(i))])
    }

    fn attr(a: Attribute<'a>) -> FoldResult<'a> {
        FoldResult::Results(alloc::vec![Folded::Attr(a)])
    }

    fn splat(&self, f: impl Fn(&Type<'a>) -> ApInt) -> FoldResult<'a> {
        let ty = self.ty();
        if ty == Type::I1 {
            return Self::attr(Attribute::Bool(!f(&ty).is_zero()));
        }
        match &ty {
            Type::Shaped(s) => Self::attr(Const::splat(Scalar::Int(f(&s.elem)), ty.clone()).into()),
            t => Self::attr(Attribute::integer(f(t).signed(), t.clone())),
        }
    }

    fn zero(&self) -> FoldResult<'a> {
        self.splat(|t| ApInt::new(t.bit_width().unwrap_or(32), 0))
    }

    fn bool_(&self, v: bool) -> FoldResult<'a> {
        self.splat(|_| ApInt::new(1, i128::from(v)))
    }

    fn binary(&self, result_bool: bool, f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> FoldResult<'a> {
        if let Some(p) = self.poison() {
            return p;
        }
        let (Some(a), Some(b)) = (self.cst(0), self.cst(1)) else { return FoldResult::Failed };
        let n = a.values.len().max(b.values.len());
        let mut out = Vec::new();
        for i in 0..n {
            let (Some(x), Some(y)) = (a.at(i).int(), b.at(i).int()) else { return FoldResult::Failed };
            let Some(r) = f(x, y) else { return FoldResult::Failed };
            out.push(Scalar::Int(r));
        }
        self.result(out, result_bool, a.elements || b.elements)
    }

    fn poison(&self) -> Option<FoldResult<'a>> {
        self.c.iter().flatten().find(|a| a.is_poison()).map(|a| Self::attr(a.clone()))
    }

    fn unary(&self, f: impl Fn(ApInt) -> ApInt) -> FoldResult<'a> {
        if let Some(p) = self.poison() {
            return p;
        }
        let Some(a) = self.cst(0) else { return FoldResult::Failed };
        let mut out = Vec::new();
        for i in 0..a.values.len() {
            let Some(x) = a.at(i).int() else { return FoldResult::Failed };
            out.push(Scalar::Int(f(x)));
        }
        self.result(out, false, a.elements)
    }

    fn result(&self, values: Vec<Scalar>, _bool: bool, elements: bool) -> FoldResult<'a> {
        let ty = self.ty();
        if ty == Type::I1 {
            return Self::attr(Attribute::Bool(matches!(values[0], Scalar::Int(i) if !i.is_zero())));
        }
        Self::attr(Const { ty, values, elements }.into())
    }

    fn cmp(&self, same: bool, f: impl Fn(ApInt, ApInt) -> bool) -> FoldResult<'a> {
        if self.v(0) == self.v(1) {
            return self.bool_(same);
        }
        self.binary(true, |a, b| Some(ApInt::new(1, i128::from(f(a, b)))))
    }

    fn shift(&self, f: impl Fn(ApInt, u32) -> ApInt) -> FoldResult<'a> {
        if self.int(1).is_some_and(ApInt::is_zero) {
            return self.value(0);
        }
        self.binary(false, |a, b| (b.bits() < u128::from(a.width)).then(|| f(a, b.bits() as u32)))
    }

    pub(super) fn fold(&mut self, kind: SpirvFold) -> FoldResult<'a> {
        let one = |i: Option<ApInt>| i.is_some_and(|x| x.bits() == 1 || (x.width == 1 && x.bits() == 1));
        let zero = |i: Option<ApInt>| i.is_some_and(ApInt::is_zero);
        let w = |a: &ApInt| a.width;
        match kind {
            SpirvFold::Constant => self.b.get::<spirv::ConstantOp<'a>>(self.op).map_or(FoldResult::Failed, |c| Self::attr(c.value.clone())),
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
                let d = self.b.defining_op(self.v(0)).expect("defined");
                FoldResult::Results(alloc::vec![Folded::Value(self.b.operand(d, 0))])
            }
            SpirvFold::SNegate => self.unary(|a| ApInt::new(a.width, a.signed().wrapping_neg())),
            SpirvFold::Not => self.unary(|a| ApInt::from_bits(a.width, !a.bits())),
            SpirvFold::LogicalNot => self.unary(|a| ApInt::new(1, i128::from(a.is_zero()))),
            SpirvFold::LogicalAnd => match self.int(1) {
                Some(b) if !b.is_zero() => self.value(0),
                Some(_) => self.c[1].clone().map_or(FoldResult::Failed, Self::attr),
                None => FoldResult::Failed,
            },
            SpirvFold::LogicalOr => match self.int(1) {
                Some(b) if !b.is_zero() => self.c[1].clone().map_or(FoldResult::Failed, Self::attr),
                Some(_) => self.value(0),
                None => FoldResult::Failed,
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
                Some(m) if def_of::<O, spirv::UConvertOp<'a>>(self.b, self.v(0)).is_some_and(|d| {
                    let bits = self.b.value_type(self.b.operand(d, 0)).element_type().bit_width().unwrap_or(0);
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
            SpirvFold::Bitcast if *self.b.value_type(self.v(0)) == self.ty() => self.value(0),
            SpirvFold::Bitcast => self.bitcast_chain(),
            SpirvFold::CompositeExtract => self.composite_extract(),
        }
    }
}

impl<'a, O: SpirvRegistry<'a>> Folder<'_, 'a, O> {
    /// Whether operand 0 is defined by an op of `kind` (an involution: negate or not)
    fn involution_of(&self, kind: SpirvFold) -> bool {
        let v = self.v(0);
        match kind {
            SpirvFold::SNegate => def_of::<O, spirv::SNegateOp<'a>>(self.b, v).is_some(),
            SpirvFold::Not => def_of::<O, spirv::NotOp<'a>>(self.b, v).is_some(),
            SpirvFold::LogicalNot => def_of::<O, spirv::LogicalNotOp<'a>>(self.b, v).is_some(),
            _ => false,
        }
    }

    fn select_elements(&self) -> FoldResult<'a> {
        let (Some(c), Some(t), Some(f)) = (self.cst(0), self.cst(1), self.cst(2)) else { return FoldResult::Failed };
        if !(c.elements && t.elements && f.elements) {
            return FoldResult::Failed;
        }
        let Some(n) = t.ty.element_count() else { return FoldResult::Failed };
        let mut values = Vec::with_capacity(n);
        for i in 0..n {
            let Some(cond) = c.at(i).int() else { return FoldResult::Failed };
            values.push(if cond.is_zero() { f.at(i) } else { t.at(i) });
        }
        if values.windows(2).all(|w| w[0] == w[1]) {
            values.truncate(1);
        }
        Self::attr(Const { ty: t.ty.clone(), values, elements: true }.into())
    }

    fn bitcast_chain(&mut self) -> FoldResult<'a> {
        let Some(prev) = def_of::<O, spirv::BitcastOp<'a>>(self.b, self.v(0)) else { return FoldResult::Failed };
        let input = self.b.operand(prev, 0);
        if *self.b.value_type(input) == self.ty() {
            return FoldResult::Results(alloc::vec![Folded::Value(input)]);
        }
        self.b.set_operand(self.op, 0, input);
        FoldResult::InPlace
    }

    fn composite_extract(&self) -> FoldResult<'a> {
        let indices = prop(self.b, self.op, "indices");
        let Some(Attribute::Array(idx)) = &indices else { return FoldResult::Failed };
        let idx: Vec<i64> = idx.iter().filter_map(|a| Const::try_from(a).ok()?.as_int().map(|i| i.signed() as i64)).collect();
        let mut composite = self.v(0);
        while let Some(ins) = def_of::<O, spirv::CompositeInsertOp<'a>>(self.b, composite) {
            if prop(self.b, ins, "indices") == indices {
                return FoldResult::Results(alloc::vec![Folded::Value(self.b.operand(ins, 0))]);
            }
            composite = self.b.operand(ins, 1);
        }
        if let Some(cons) = def_of::<O, spirv::CompositeConstructOp<'a>>(self.b, composite)
            && let [i] = idx[..]
        {
            let parts = self.b.operands(cons);
            let ty = self.b.value_type(self.b.result(cons, 0));
            let n = match SpirvType::try_from(ty) {
                Ok(SpirvType::Array { len, .. }) => Some(len as usize),
                Ok(SpirvType::Struct { members: Some(ms), .. }) => Some(ms.len()),
                Ok(_) => None,
                Err(()) => ty.element_count(),
            };
            if n == Some(parts.len()) && (i as usize) < parts.len() {
                return FoldResult::Results(alloc::vec![Folded::Value(parts[i as usize])]);
            }
        }
        match self.c.first().cloned().flatten().and_then(|a| Self::element(a, &idx)) {
            Some(a) => Self::attr(a),
            None => FoldResult::Failed,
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

pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

pub(super) fn types<'a, O: Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

pub(super) fn result_ty<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
    ssa.value_type(ssa.result(op, 0)).clone()
}

pub(super) fn replace_by<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: (T, OperationState<'a>)) -> OpId {
    rw.replace_with(op, new.0, new.1)
}



/// The value of a `spirv.Constant` defining `v` (a bool as an `i1`)
pub(super) fn constant<'a, O: SpirvRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<Const<'a>> {
    let c = b.get::<spirv::ConstantOp<'a>>(b.defining_op(v)?)?;
    match &c.value {
        Attribute::Bool(x) => Some(Const::int(ApInt::new(1, i128::from(*x)), Type::I1)),
        a => Const::try_from(a).ok(),
    }
}

pub(super) fn is_int<'a, O: SpirvRegistry<'a>>(b: &SSA<'a, O>, v: ValueId, want: i128) -> bool {
    constant(b, v).is_some_and(|c| c.is_splat() && c.at(0).int().is_some_and(|i| i.signed() == want || (want == 1 && i.bits() == 1)))
}

fn fold_binary<'a>(a: &Const<'a>, b: &Const<'a>, ty: &Type<'a>, f: impl Fn(ApInt, ApInt) -> ApInt) -> Option<Attribute<'a>> {
    let n = a.values.len().max(b.values.len());
    let values = (0..n).map(|i| Some(Scalar::Int(f(a.at(i).int()?, b.at(i).int()?)))).collect::<Option<Vec<_>>>()?;
    Some(Const { ty: ty.clone(), values, elements: a.elements || b.elements }.into())
}

/// A `spirv.Constant` of `value`, of type `ty`, at the insertion point
pub(super) fn spirv_constant<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
    rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty }, Vec::new(), None))
}

/// The zero of integer type `ty` (a splat for a vector)
pub(super) fn zero_of<'a>(ty: &Type<'a>) -> Attribute<'a> {
    match ty {
        Type::Shaped(s) => Const::splat(Scalar::Int(ApInt::zero(s.elem.bit_width().unwrap_or(32))), ty.clone()).into(),
        t => Attribute::integer(0, t.clone()),
    }
}

/// `op` replaced by a `spirv.CompositeConstruct` of `parts`
pub(super) fn construct<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, parts: &[ValueId]) {
    let b = rw.ssa();
    let new = spirv::CompositeConstructOpParts { constituents: parts.to_vec(), constituents_ty: types(b, parts), result: result_ty(b, op) };
    rw.replace_with(op, spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(new, Vec::new(), None));
}

fn constant_pair<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, first: Attribute<'a>, second: Attribute<'a>) {
    let constant = result_ty(rw.ssa(), op);
    let value = Attribute::Array(alloc::vec![first, second]);
    rw.replace_with(op, spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None));
}

/// `spirv.IAddCarry` / `spirv.ISubBorrow` of a zero or of two constants
pub(super) fn extended_binary<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, sub: bool) -> bool {
    let b = rw.ssa();
    let (lhs, rhs) = (b.operand(op, 0), b.operand(op, 1));
    if is_int(b, rhs, 0) {
        construct(rw, op, &if sub { [lhs, rhs] } else { [rhs, lhs] });
        return true;
    }
    let (Some(x), Some(y)) = (constant(b, lhs), constant(b, rhs)) else { return false };
    let ct = b.value_type(lhs).clone();
    let Some(low) = fold_binary(&x, &y, &ct, |x, y| if sub { x.sub(y) } else { x.add(y) }) else { return false };
    let wrap = fold_binary(&x, &y, &ct, |x, y| {
        let wrapped = if sub { x.unsigned() < y.unsigned() } else { x.add(y).unsigned() < x.unsigned() };
        ApInt::new(x.width, i128::from(wrapped))
    });
    let Some(wrap) = wrap else { return false };
    constant_pair(rw, op, low, wrap);
    true
}

/// `spirv.SMulExtended` / `spirv.UMulExtended` of a zero or of two constants
pub(super) fn mul_extended<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, signed: bool) -> bool {
    let b = rw.ssa();
    let (lhs, rhs) = (b.operand(op, 0), b.operand(op, 1));
    let ct = b.value_type(lhs).clone();
    if is_int(b, rhs, 0) {
        rw.set_before(op);
        let z = spirv_constant(rw, zero_of(&ct), ct);
        construct(rw, op, &[z, z]);
        return true;
    }
    let (Some(x), Some(y)) = (constant(b, lhs), constant(b, rhs)) else { return false };
    let Some(low) = fold_binary(&x, &y, &ct, |x, y| x.mul(y)) else { return false };
    let high = fold_binary(&x, &y, &ct, |x, y| {
        let w = x.width;
        if signed { ApInt::new(w, (x.signed() * y.signed()) >> w) } else { ApInt::from_bits(w, (x.unsigned() * y.unsigned()) >> w) }
    });
    let Some(high) = high else { return false };
    constant_pair(rw, op, low, high);
    true
}

/// The equality comparisons `spirv.LogicalNot` of one negates
#[derive(Clone, Copy)]
pub(super) enum Eq {
    IEqual,
    INotEqual,
    LogicalEqual,
    LogicalNotEqual,
}

impl Eq {
    fn def<'a, O: SpirvRegistry<'a>>(self, b: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        match self {
            Eq::IEqual => def_of::<O, spirv::IEqualOp<'a>>(b, v),
            Eq::INotEqual => def_of::<O, spirv::INotEqualOp<'a>>(b, v),
            Eq::LogicalEqual => def_of::<O, spirv::LogicalEqualOp<'a>>(b, v),
            Eq::LogicalNotEqual => def_of::<O, spirv::LogicalNotEqualOp<'a>>(b, v),
        }
    }

    /// `op` replaced by this comparison of `l` and `r`
    fn replace<'a, O: SpirvRegistry<'a>>(self, rw: &mut Rewriter<'_, 'a, O>, op: OpId, l: ValueId, r: ValueId) {
        let (operand1_ty, result) = (rw.ssa().value_type(l).clone(), result_ty(rw.ssa(), op));
        let (operand1, operand2) = (l, r);
        match self {
            Eq::IEqual => rw.replace_with(op, spirv::IEqualOp::default(), spirv::IEqualOp::state(spirv::IEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Eq::INotEqual => rw.replace_with(op, spirv::INotEqualOp::default(), spirv::INotEqualOp::state(spirv::INotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Eq::LogicalEqual => rw.replace_with(op, spirv::LogicalEqualOp::default(), spirv::LogicalEqualOp::state(spirv::LogicalEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            Eq::LogicalNotEqual => rw.replace_with(op, spirv::LogicalNotEqualOp::default(), spirv::LogicalNotEqualOp::state(spirv::LogicalNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
        };
    }
}

/// `not(from(a, b))` → `to(a, b)`
pub(super) fn negate_compare<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, from: Eq, to: Eq) -> bool {
    let b = rw.ssa();
    let Some(cmp) = from.def(b, b.operand(op, 0)) else { return false };
    let (l, r) = (b.operand(cmp, 0), b.operand(cmp, 1));
    to.replace(rw, op, l, r);
    true
}

/// The less-than comparisons a clamp is made of, and the clamp each makes
#[derive(Clone, Copy)]
enum ClampCmp {
    FOrdLessThan,
    FOrdLessThanEqual,
    SLessThan,
    SLessThanEqual,
    ULessThan,
    ULessThanEqual,
}

impl ClampCmp {
    const ALL: [ClampCmp; 6] = [ClampCmp::FOrdLessThan, ClampCmp::FOrdLessThanEqual, ClampCmp::SLessThan, ClampCmp::SLessThanEqual, ClampCmp::ULessThan, ClampCmp::ULessThanEqual];

    fn def<'a, O: SpirvRegistry<'a>>(self, b: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        match self {
            ClampCmp::FOrdLessThan => def_of::<O, spirv::FOrdLessThanOp<'a>>(b, v),
            ClampCmp::FOrdLessThanEqual => def_of::<O, spirv::FOrdLessThanEqualOp<'a>>(b, v),
            ClampCmp::SLessThan => def_of::<O, spirv::SLessThanOp<'a>>(b, v),
            ClampCmp::SLessThanEqual => def_of::<O, spirv::SLessThanEqualOp<'a>>(b, v),
            ClampCmp::ULessThan => def_of::<O, spirv::ULessThanOp<'a>>(b, v),
            ClampCmp::ULessThanEqual => def_of::<O, spirv::ULessThanEqualOp<'a>>(b, v),
        }
    }
}

/// `select(cmp(select(cmp(min, x), x, min), max), .., max)` and the mirrored form → a GL clamp
pub(super) fn clamp<'a, O: SpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let select = |v: ValueId| def_of::<O, spirv::SelectOp<'a>>(b, v);
    let [c, t, f] = b.operands(op)[..] else { return false };
    let found = ClampCmp::ALL.iter().find_map(|cmp| {
        let outer = cmp.def(b, c)?;
        let [l, r] = b.operands(outer)[..] else { return None };
        let first = (|| {
            let inner = select(l)?;
            let [ic, it, if_] = b.operands(inner)[..] else { return None };
            let icmp = cmp.def(b, ic)?;
            let [min, input] = b.operands(icmp)[..] else { return None };
            (it == input && if_ == min && r == f && t == l).then_some([input, min, f])
        })();
        let second = || {
            let inner = select(f)?;
            let [ic, it, if_] = b.operands(inner)[..] else { return None };
            let icmp = cmp.def(b, ic)?;
            let [input, min] = b.operands(icmp)[..] else { return None };
            (l == t && r == input && it == min && if_ == input).then_some([input, min, t])
        };
        Some((*cmp, first.or_else(second)?))
    });
    let Some((cmp, [x, y, z])) = found else { return false };
    let result = result_ty(b, op);
    match cmp {
        ClampCmp::FOrdLessThan | ClampCmp::FOrdLessThanEqual => rw.replace_with(op, spirv::GLFClampOp::default(), spirv::GLFClampOp::state(spirv::GLFClampOpParts { x, y, z, result }, Vec::new(), None)),
        ClampCmp::SLessThan | ClampCmp::SLessThanEqual => rw.replace_with(op, spirv::GLSClampOp::default(), spirv::GLSClampOp::state(spirv::GLSClampOpParts { x, y, z, result }, Vec::new(), None)),
        ClampCmp::ULessThan | ClampCmp::ULessThanEqual => rw.replace_with(op, spirv::GLUClampOp::default(), spirv::GLUClampOp::state(spirv::GLUClampOpParts { x, y, z, result }, Vec::new(), None)),
    };
    true
}

/// Whether `ty` is a scalar or a vector (what a `spirv.Select` takes)
pub(super) fn scalar_or_vector(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Integer { .. } | Type::Float(_)) || matches!(ty, Type::Shaped(s) if s.kind == ShapedKind::Vector)
}

/// spirv's constants (upstream `SPIRVDialect::materializeConstant`): a `ub.poison` of a poison, a
/// `spirv.Constant` otherwise
pub struct SpirvConstants;

impl<'a, O: SpirvRegistry<'a>> Materialize<'a, O> for SpirvConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        if value.is_poison() {
            let state = ub::PoisonOp::state(ub::PoisonOpParts { result: ty.clone() }, Vec::new(), None);
            return Some(r.put(ub::PoisonOp { value: Some(value.clone()) }, state));
        }
        Some(spirv_constant(r, value.clone(), ty.clone()))
    }
}
