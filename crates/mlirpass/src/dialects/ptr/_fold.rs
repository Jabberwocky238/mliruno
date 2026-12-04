//! The folds of ptr's ops (upstream `PtrDialect.cpp`): a constant to its value; `from_ptr` of a
//! `to_ptr` (with its metadata, when the type has some) and `to_ptr` of a `from_ptr` to the value
//! they started from, through chains of them; `ptr_add` of a zero offset to its base

use mlircontext::{Const, Contains, OpId, Registry, Type, ValueId, SSA};
use mlirformat::ptr::{ConstantOp, FromPtrOp, GetMetadataOp, ToPtrOp};

use crate::rewrite::{FoldResult, Folded, Operands};

/// What ptr's folds ask of a registry: the ops they look for among the definitions of operands
pub(super) trait PtrRegistry<'a>: Registry + Contains<ConstantOp<'a>> + Contains<FromPtrOp<'a>> + Contains<ToPtrOp<'a>> + Contains<GetMetadataOp<'a>> {}

impl<'a, O: Registry + Contains<ConstantOp<'a>> + Contains<FromPtrOp<'a>> + Contains<ToPtrOp<'a>> + Contains<GetMetadataOp<'a>>> PtrRegistry<'a> for O {}

fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

fn has_metadata(ty: &Type<'_>) -> bool {
    !matches!(ty, Type::Extended(e) if e.name == "ptr.ptr")
}

pub(super) fn constant<'a, O: PtrRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    ssa.get::<ConstantOp<'a>>(op).map_or(FoldResult::Failed, |c| Folded::Attr(c.value.clone()).into())
}

pub(super) fn from_ptr<'a, O: PtrRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let mut like = None;
    let mut from = Some(op);
    while let Some(f) = from {
        let Some(to) = def_of::<O, ToPtrOp<'a>>(ssa, ssa.operand(f, 0)) else { break };
        let src = ssa.operand(to, 0);
        let ty = ssa.value_type(ssa.result(f, 0));
        if ssa.value_type(src) != ty {
            break;
        }
        if !has_metadata(ty) {
            like = Some(src);
        } else if let Some(md) = ssa.operands(f).get(1)
            && def_of::<O, GetMetadataOp<'a>>(ssa, *md).is_some_and(|m| ssa.operand(m, 0) == src)
        {
            like = Some(src);
        }
        from = like.and_then(|v| def_of::<O, FromPtrOp<'a>>(ssa, v));
    }
    like.map_or(FoldResult::Failed, |v| Folded::Value(v).into())
}

pub(super) fn to_ptr<'a, O: PtrRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let mut ptr = None;
    let mut to = Some(op);
    while let Some(t) = to {
        let Some(from) = def_of::<O, FromPtrOp<'a>>(ssa, ssa.operand(t, 0)) else { break };
        let p = ssa.operand(from, 0);
        ptr = Some(p);
        to = def_of::<O, ToPtrOp<'a>>(ssa, p);
    }
    ptr.map_or(FoldResult::Failed, |v| Folded::Value(v).into())
}

pub(super) fn ptr_add<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
    let zero = c.get(1).cloned().flatten().and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_int()).is_some_and(|i| i.is_zero());
    if zero { Folded::Value(ssa.operand(op, 0)).into() } else { FoldResult::Failed }
}
