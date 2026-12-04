use mlirformat::{Attribute, Const, Type};

use crate::{Body, Fold, Folded, OpId};
use mlirformat::ApInt;
use mlirformat::index;

const INDEX_BITS: u32 = 64;
const NARROW_BITS: u32 = 32;

#[derive(Clone, Copy)]
enum Binary {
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

crate::patterns::canonicalize::op_folds!(implement_folds, IndexCanon::fold;
    index::ConstantOp => None,
    index::AddOp => Some(Binary::Add),
    index::SubOp => Some(Binary::Sub),
    index::MulOp => Some(Binary::Mul),
    index::DivSOp => Some(Binary::DivS),
    index::DivUOp => Some(Binary::DivU),
    index::RemSOp => Some(Binary::RemS),
    index::RemUOp => Some(Binary::RemU),
    index::MaxSOp => Some(Binary::MaxS),
    index::MaxUOp => Some(Binary::MaxU),
    index::MinSOp => Some(Binary::MinS),
    index::MinUOp => Some(Binary::MinU),
    index::ShlOp => Some(Binary::Shl),
    index::ShrSOp => Some(Binary::ShrS),
    index::ShrUOp => Some(Binary::ShrU),
    index::AndOp => Some(Binary::And),
    index::OrOp => Some(Binary::Or),
    index::XOrOp => Some(Binary::Xor),
);

pub struct IndexCanon;

impl IndexCanon {
    fn int(a: Option<&Attribute<'_>>) -> Option<ApInt> {
        Const::try_from(a?).ok().filter(|k| !k.elements)?.as_int()
    }

    /// Folds an index op: a binary one of `k`, the constant when `None`
    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], k: Option<Binary>) -> Fold<'a> {
        let Some(k) = k else {
            return b[op].typed::<index::ConstantOp>().map_or(Fold::Failed, |k| Folded::Attr(Attribute::index(k.value)).into());
        };
        let (l, r) = (Self::int(c.first().and_then(Option::as_ref)), Self::int(c.get(1).and_then(Option::as_ref)));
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
        let x = b[op].operands()[0];
        match (k, r) {
            (Binary::Add | Binary::Sub, Some(r)) if r.is_zero() => Folded::Value(x).into(),
            (Binary::Mul, Some(r)) if r.is_one() => Folded::Value(x).into(),
            _ => Fold::Failed,
        }
    }

    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        let k = Const::try_from(value).ok().filter(|k| !k.elements && k.ty == Type::Index)?;
        let v = i64::try_from(k.as_int()?.signed()).ok()?;
        (*ty == Type::Index).then(|| alloc::boxed::Box::new(mlirformat::index::ConstantOp { value: v, result: Type::Index, ..Default::default() }) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>)
    }
}
