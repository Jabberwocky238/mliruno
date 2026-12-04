//! The folds of index's ops (upstream `IndexOps.cpp`): a binary op of two constants folds when
//! its value is the same computed on 64 and on 32 bits (the width of `index` is not known), `x + 0`,
//! `x - 0`, `x * 1` to `x`; and how index makes its constants

use mlircontext::{ApInt, Attribute, Const, Contains, OpId, Registry, Type, ValueId, SSA};
use mlirformat::index;

use crate::rewrite::{FoldResult, Folded, Materialize, Operands, Rewriter};

const INDEX_BITS: u32 = 64;
const NARROW_BITS: u32 = 32;

#[derive(Clone, Copy)]
pub(super) enum Binary {
    Add,
    Sub,
    Mul,
    DivS,
    DivU,
    RemS,
    RemU,
    MaxS,
    MaxU,
    MinS,
    MinU,
    Shl,
    ShrS,
    ShrU,
    And,
    Or,
    Xor,
}

impl Binary {
    fn unchecked(self) -> bool {
        matches!(self, Binary::Add | Binary::Sub | Binary::Mul)
    }

    fn apply(self, a: ApInt, b: ApInt) -> Option<ApInt> {
        let bits = a.width;
        Some(match self {
            Binary::Add => a.add(b),
            Binary::Sub => a.sub(b),
            Binary::Mul => a.mul(b),
            Binary::DivS => a.sdiv(b)?,
            Binary::DivU => a.udiv(b)?,
            Binary::RemS => a.srem(b)?,
            Binary::RemU => a.urem(b)?,
            Binary::MaxS => if a.scmp(b).is_ge() { a } else { b },
            Binary::MaxU => if a.ucmp(b).is_ge() { a } else { b },
            Binary::MinS => if a.scmp(b).is_le() { a } else { b },
            Binary::MinU => if a.ucmp(b).is_le() { a } else { b },
            Binary::Shl | Binary::ShrS | Binary::ShrU if b.unsigned() >= u128::from(bits) => return None,
            Binary::Shl => a.shl(b.unsigned() as u32),
            Binary::ShrS => a.ashr(b.unsigned() as u32),
            Binary::ShrU => a.lshr(b.unsigned() as u32),
            Binary::And => a.and(b),
            Binary::Or => a.or(b),
            Binary::Xor => a.xor(b),
        })
    }
}


fn int(a: Option<&Attribute<'_>>) -> Option<ApInt> {
    Const::try_from(a?).ok().filter(|k| !k.elements)?.as_int()
}

/// The fold of `index.constant`: its value
pub(super) fn constant<'a, O: Registry + Contains<index::ConstantOp<'a>>>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    ssa.get::<index::ConstantOp<'a>>(op).map_or(FoldResult::Failed, |k| Folded::Attr(Attribute::index(k.value)).into())
}

/// The fold of a binary index op of kind `k`
pub(super) fn binary<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId, c: Operands<'_, 'a>, k: Binary) -> FoldResult<'a> {
    {
        let (l, r) = (int(c.first().and_then(Option::as_ref)), int(c.get(1).and_then(Option::as_ref)));
        if let (Some(l), Some(r)) = (l, r) {
            let (l, r) = (l.sext(INDEX_BITS), r.sext(INDEX_BITS));
            let wide = k.apply(l, r);
            let checked = k.unchecked() || match (wide, k.apply(l.trunc(NARROW_BITS), r.trunc(NARROW_BITS))) {
                (Some(w), Some(n)) => w.trunc(NARROW_BITS) == n,
                _ => false,
            };
            if let Some(w) = wide.filter(|_| checked) {
                return Folded::Attr(Attribute::index(w.signed() as i64)).into();
            }
        }
        let x = ssa.operand(op, 0);
        match (k, r) {
            (Binary::Add | Binary::Sub, Some(r)) if r.is_zero() => Folded::Value(x).into(),
            (Binary::Mul, Some(r)) if r.is_one() => Folded::Value(x).into(),
            _ => FoldResult::Failed,
        }
    }
}

/// index's constants (upstream `IndexDialect::materializeConstant`): an `index.constant` of an
/// `index` value
pub struct IndexConstants;

impl<'a, O: Registry + Contains<index::ConstantOp<'a>>> Materialize<'a, O> for IndexConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let k = Const::try_from(value).ok().filter(|k| !k.elements && k.ty == Type::Index)?;
        let v = i64::try_from(k.as_int()?.signed()).ok()?;
        if *ty != Type::Index {
            return None;
        }
        let state = index::ConstantOp::state(index::ConstantOpParts { result: Type::Index }, alloc::vec::Vec::new(), None);
        Some(r.put(index::ConstantOp { value: v, ..Default::default() }, state))
    }
}
