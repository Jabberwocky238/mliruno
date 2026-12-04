use alloc::vec;
use alloc::vec::Vec;
use mlirformat::arith;

use mlirformat::{Attribute, Dim, ShapedKind, Type};

use crate::{Body, Fold, Folded, OpId, Rewriter, ValueId};
use mlirformat::{ApInt, Const, Scalar};
use mlirformat::{shape, tensor};

struct Shp;

impl Shp {
    fn is(t: &Type<'_>, name: &str) -> bool {
        matches!(t, Type::Extended(e) if e.name.strip_prefix("shape.") == Some(name) && e.body.is_none())
    }

    fn extent_tensor(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.as_ref().is_some_and(|d| d.len() == 1) && *s.elem == Type::Index)
    }

    fn index_tensor<'a>(v: &[i64]) -> Attribute<'a> {
        let values = v.iter().map(|x| Scalar::Int(ApInt::new(64, i128::from(*x)))).collect();
        Const { ty: Type::tensor(&[v.len() as i64], Type::Index), values, elements: true }.into()
    }

    fn index<'a>(v: i64) -> Attribute<'a> {
        Const::int(ApInt::new(64, i128::from(v)), Type::Index).into()
    }

    fn ints(a: &Attribute<'_>) -> Option<Vec<i64>> {
        let c = Const::try_from(a).ok().filter(|c| c.elements)?;
        let n = c.ty.element_count()?;
        (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i64)).collect()
    }

    fn int(a: &Attribute<'_>) -> Option<i64> {
        Const::try_from(a).ok().filter(|c| !c.elements)?.as_int().map(|x| x.signed() as i64)
    }
}

impl<'a> Body<'a> {
    fn shape_vec(&self, v: ValueId) -> Option<Vec<i64>> {
        if let Some(s) = self.def_of::<shape::ShapeOfOp>(v) {
            return (self[self[s].operands()[0]].ty).dims();
        }
        Shp::ints(&self.constant_of(v)?)
    }

    fn shape_const_index(&self, v: ValueId) -> Option<i64> {
        let d = self.def_op(v)?;
        if self[d].is::<shape::ConstSizeOp>() || self[d].is::<arith::Constant>() { Shp::int(&self[d].get("value")?) } else { None }
    }

}

impl<'a> Rewriter<'_, 'a> {
    fn remove_duplicate_operands(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let mut unique: Vec<ValueId> = Vec::new();
        for v in &b[op].operands() {
            if !unique.contains(v) {
                unique.push(*v);
            }
        }
        if unique.len() == b[op].operands().len() {
            return false;
        }
        let types = b.types(&b[op].results);
        self.set_before(op);
        let new = self.remake(op, &unique, &types);
        let results = self.body[new].results.to_vec();
        self.replace_op(op, &results);
        true
    }

    fn remove_empty_shape_operands(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let empty = |v: &ValueId| {
            b[*v].ty.dims().is_some_and(|d| d.first() == Some(&0)) && matches!(b[*v].ty, Type::Shaped(_))
                || b.def_of::<shape::ConstShapeOp>(*v).and_then(|c| b[c].get("shape")).as_ref().and_then(Shp::ints).is_some_and(|s| s.is_empty())
        };
        let kept: Vec<ValueId> = b[op].operands().iter().copied().filter(|v| !empty(v)).collect();
        let types = b.types(&b[op].results);
        if kept.is_empty() {
            self.replace_by(op, shape::ConstShapeOp { shape: Shp::index_tensor(&[]), result: types[0].clone(), ..Default::default() });
            return true;
        }
        if kept.len() == b[op].operands().len() {
            return false;
        }
        self.set_before(op);
        let new = self.remake(op, &kept, &types);
        let results = self.body[new].results.to_vec();
        self.replace_op(op, &results);
        true
    }

    fn skip_lossy_casts(&mut self, op: OpId) -> bool {
        let b = &*self.body;
        let mut changed = false;
        let ops: Vec<ValueId> = b[op]
            .operands()
            .iter()
            .map(|v| match b.def_of::<tensor::CastOp>(*v) {
                Some(c) if b[*v].ty.dims().is_some_and(|d| d.first() == Some(&Dim::DYNAMIC)) => {
                    changed = true;
                    b[c].operands()[0]
                }
                _ => *v,
            })
            .collect();
        if !changed {
            return false;
        }
        self.modify(op, |b| b.set_operands(op, ops));
        true
    }

    fn inline_assuming(&mut self, op: OpId) {
        let before = self.body[op].parent.expect("placed");
        let after = self.split_block(before, op);
        let region = self.body[op].regions()[0];
        let inner = self.body[region].blocks[0];
        let yield_op = self.body.last_op(inner).expect("terminated");
        let parent_region = self.body[before].parent.expect("in region");
        self.inline_region_before(region, parent_region, Some(after));
        let values = self.body[yield_op].operands();
        self.replace_op(op, &values);
        self.erase_op(yield_op);
        self.merge_blocks(inner, before, &[]);
        self.merge_blocks(after, before, &[]);
    }
}

/// The shape ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShapeFold {
    Any,
    Add,
    Mul,
    Div,
    AssumingAll,
    Broadcast,
    Concat,
    ConstShape,
    ConstSize,
    ConstWitness,
    CstrBroadcastable,
    CstrEq,
    CstrRequire,
    IndexToSize,
    SizeToIndex,
    Dim,
    ShapeEq,
    FromExtents,
    GetExtent,
    IsBroadcastable,
    Rank,
    NumElements,
    Max,
    Min,
    SplitAt,
    ToExtentTensor,
}

crate::patterns::canonicalize::op_folds!(implement_folds, ShapeCanon::fold;
    shape::AnyOp => ShapeFold::Any,
    shape::AddOp => ShapeFold::Add,
    shape::MulOp => ShapeFold::Mul,
    shape::DivOp => ShapeFold::Div,
    shape::AssumingAllOp => ShapeFold::AssumingAll,
    shape::BroadcastOp => ShapeFold::Broadcast,
    shape::ConcatOp => ShapeFold::Concat,
    shape::ConstShapeOp => ShapeFold::ConstShape,
    shape::ConstSizeOp => ShapeFold::ConstSize,
    shape::ConstWitnessOp => ShapeFold::ConstWitness,
    shape::CstrBroadcastableOp => ShapeFold::CstrBroadcastable,
    shape::CstrEqOp => ShapeFold::CstrEq,
    shape::CstrRequireOp => ShapeFold::CstrRequire,
    shape::IndexToSizeOp => ShapeFold::IndexToSize,
    shape::SizeToIndexOp => ShapeFold::SizeToIndex,
    shape::DimOp => ShapeFold::Dim,
    shape::ShapeEqOp => ShapeFold::ShapeEq,
    shape::FromExtentsOp => ShapeFold::FromExtents,
    shape::GetExtentOp => ShapeFold::GetExtent,
    shape::IsBroadcastableOp => ShapeFold::IsBroadcastable,
    shape::RankOp => ShapeFold::Rank,
    shape::NumElementsOp => ShapeFold::NumElements,
    shape::MaxOp => ShapeFold::Max,
    shape::MinOp => ShapeFold::Min,
    shape::SplitAtOp => ShapeFold::SplitAt,
    shape::ToExtentTensorOp => ShapeFold::ToExtentTensor,
);

pub struct ShapeCanon;


impl ShapeCanon {
    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        if value.is_poison() {
            return Some(alloc::boxed::Box::new(mlirformat::ub::PoisonOp { value: Some(value.clone()), result: ty.clone(), ..Default::default() }));
        }
        if Shp::is(ty, "shape") || Shp::extent_tensor(ty) {
            return Some(alloc::boxed::Box::new(mlirformat::shape::ConstShapeOp { shape: value.clone(), result: ty.clone(), ..Default::default() }));
        }
        if Shp::is(ty, "size") {
            return Some(alloc::boxed::Box::new(mlirformat::shape::ConstSizeOp { value: value.clone(), result: ty.clone(), ..Default::default() }));
        }
        if Shp::is(ty, "witness") {
            return Some(alloc::boxed::Box::new(mlirformat::shape::ConstWitnessOp { passing: value.clone(), result: ty.clone(), ..Default::default() }));
        }
        crate::ArithCanon::materialize(value, ty)
    }

    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: ShapeFold) -> Fold<'a> {
        let attr = |a: Attribute<'a>| Folded::Attr(a).into();
        let ints = |k: usize| c.get(k).cloned().flatten().and_then(|a| Shp::ints(&a));
        let int = |k: usize| c.get(k).cloned().flatten().and_then(|a| Shp::int(&a));
        let ops = b[op].operands();
        let Some(rt) = b[op].results.first().map(|r| b[*r].ty.clone()) else { return Fold::Failed };
        match kind {
            ShapeFold::Any => c.last().cloned().flatten().map_or(Fold::Failed, attr),
            ShapeFold::Add | ShapeFold::Mul | ShapeFold::Div => {
                if b[op].is::<shape::AddOp>() && b.constant_of(ops[1]).and_then(|a| Shp::int(&a)) == Some(0) {
                    return Folded::Value(ops[0]).into();
                }
                if b[op].is::<shape::AddOp>()
                    && let Some(p) = c.iter().flatten().find(|a| a.is_poison())
                {
                    return attr(p.clone());
                }
                let (Some(l), Some(r)) = (int(0), int(1)) else { return Fold::Failed };
                match kind {
                    ShapeFold::Add => attr(Shp::index(l.wrapping_add(r))),
                    ShapeFold::Mul => attr(Shp::index(l.wrapping_mul(r))),
                    _ if r == 0 => Fold::Failed,
                    _ => {
                        let (q, rem) = (l.wrapping_div(r), l.wrapping_rem(r));
                        attr(Shp::index(if q < 0 && rem != 0 { q - 1 } else { q }))
                    }
                }
            }
            ShapeFold::AssumingAll => {
                for idx in (0..ops.len()).rev() {
                    let Some(a) = c[idx].clone() else { return Fold::Failed };
                    let mut rest = b[op].operands();
                    rest.remove(idx);
                    b.set_operands(op, rest);
                    if a == Attribute::Bool(false) {
                        return attr(a);
                    }
                }
                attr(Attribute::Bool(true))
            }
            ShapeFold::Broadcast => {
                if ops.len() == 1 {
                    return if b[ops[0]].ty == rt { Folded::Value(ops[0]).into() } else { Fold::Failed };
                }
                let Some(mut res) = ints(0) else { return Fold::Failed };
                for k in 1..ops.len() {
                    let Some(next) = ints(k) else { return Fold::Failed };
                    let Some(r) = crate::patterns::Broadcast::shape(&res, &next) else { return Fold::Failed };
                    res = r;
                }
                attr(Shp::index_tensor(&res))
            }
            ShapeFold::Concat => {
                let (Some(mut l), Some(r)) = (ints(0), ints(1)) else { return Fold::Failed };
                l.extend(r);
                attr(Shp::index_tensor(&l))
            }
            ShapeFold::ConstShape => b[op].get("shape").map_or(Fold::Failed, attr),
            ShapeFold::ConstSize => b[op].get("value").map_or(Fold::Failed, attr),
            ShapeFold::ConstWitness => b[op].get("passing").map_or(Fold::Failed, attr),
            ShapeFold::CstrBroadcastable => {
                let non_scalars = c.iter().filter(|a| a.as_ref().is_none_or(|a| Shp::ints(a).is_none_or(|v| !v.is_empty()))).count();
                if non_scalars <= 1 {
                    return attr(Attribute::Bool(true));
                }
                let consts: Option<Vec<Vec<i64>>> = (0..ops.len()).map(ints).collect();
                if consts.is_some_and(|e| crate::patterns::Broadcast::known(&e)) {
                    return attr(Attribute::Bool(true));
                }
                let vecs: Option<Vec<Vec<i64>>> = ops.iter().map(|v| b.shape_vec(*v)).collect();
                if vecs.is_some_and(|e| crate::patterns::Broadcast::known(&e)) {
                    return attr(Attribute::Bool(true));
                }
                Fold::Failed
            }
            ShapeFold::CstrEq => {
                let all: Option<Vec<Vec<i64>>> = (0..ops.len()).map(ints).collect();
                match all {
                    Some(v) if v.windows(2).all(|w| w[0] == w[1]) => attr(Attribute::Bool(true)),
                    _ => Fold::Failed,
                }
            }
            ShapeFold::CstrRequire | ShapeFold::IndexToSize | ShapeFold::SizeToIndex => c[0].clone().map_or(Fold::Failed, attr),
            ShapeFold::Dim => {
                let Some(dims) = (b[ops[0]].ty).dims() else { return Fold::Failed };
                let Some(i) = b.shape_const_index(ops[1]) else { return Fold::Failed };
                match usize::try_from(i).ok().and_then(|i| dims.get(i)) {
                    Some(&d) if d != Dim::DYNAMIC => attr(Shp::index(d)),
                    _ => Fold::Failed,
                }
            }
            ShapeFold::ShapeEq => {
                if !ops.is_empty() && c[0].is_none() {
                    return Fold::Failed;
                }
                let Some(all) = (0..ops.len()).map(ints).collect::<Option<Vec<_>>>() else { return Fold::Failed };
                attr(Attribute::Bool(all.windows(2).all(|w| w[0] == w[1])))
            }
            ShapeFold::FromExtents => match (0..ops.len()).map(int).collect::<Option<Vec<_>>>() {
                Some(v) => attr(Shp::index_tensor(&v)),
                None => Fold::Failed,
            },
            ShapeFold::GetExtent => {
                let Some(v) = ints(0) else { return Fold::Failed };
                let Some(d) = b.shape_const_index(ops[1]) else { return Fold::Failed };
                match usize::try_from(d).ok().and_then(|d| v.get(d)) {
                    Some(&e) => attr(Shp::index(e)),
                    None => Fold::Failed,
                }
            }
            ShapeFold::IsBroadcastable if ops.len() < 2 => attr(Attribute::Bool(true)),
            ShapeFold::Rank => ints(0).map_or(Fold::Failed, |v| attr(Shp::index(v.len() as i64))),
            ShapeFold::NumElements => ints(0).map_or(Fold::Failed, |v| attr(Shp::index(v.iter().fold(1i64, |p, x| p.wrapping_mul(*x))))),
            ShapeFold::Max | ShapeFold::Min if ops[0] == ops[1] => Folded::Value(ops[0]).into(),
            ShapeFold::SplitAt => {
                let (Some(v), Some(mut at)) = (ints(0), int(1)) else { return Fold::Failed };
                let rank = v.len() as i64;
                if -rank > at || at > rank {
                    return Fold::Failed;
                }
                if at < 0 {
                    at += rank;
                }
                let (l, r) = v.split_at(at as usize);
                Fold::Results(vec![Folded::Attr(Shp::index_tensor(l)), Folded::Attr(Shp::index_tensor(r))])
            }
            ShapeFold::ToExtentTensor => ints(0).map_or(Fold::Failed, |v| attr(Shp::index_tensor(&v))),
            _ => Fold::Failed,
        }
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(AssumingOpRemoveUnusedResults).add(AssumingWithTrue);
        set.add(MergeAssumingAllOps).add(AssumingAllOneOp).add(AssumingAllOfCstrBroadcastable).add(AssumingAllToCstrEqCanonicalization).add(RemoveDuplicateAssumingAll);
        set.add(BroadcastConcretizeResultType).add(BroadcastFoldConstantOperands).add(BroadcastForwardSingleOperand).add(SkipLossyCastsBroadcast).add(RemoveDuplicateBroadcast).add(RemoveEmptyShapeBroadcast);
        set.add(TensorCastConstShape);
        set.add(SkipLossyCastsCstrBroadcastable).add(CstrBroadcastableEqOps).add(RemoveDuplicateCstrBroadcastable).add(RemoveEmptyShapeCstrBroadcastable);
        set.add(CstrEqEqOps);
        set.add(SizeToIndexToSize);
        set.add(RemoveDuplicateIsBroadcastable);
        set.add(RankShapeOf);
        set.add(ShapeOfCastExtentTensor).add(ShapeOfFromReshape).add(ExtractFromShapeOfExtentTensor).add(ShapeOfOpToConstShape);
        set.add(IndexToSizeToIndex);
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::CastOp, benefit = 2)]
    fn tensor_cast_const_shape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(c) = b.def_of::<shape::ConstShapeOp>(b[op].operands()[0]) else { return false };
        let rt = &b[b[op].results[0]].ty;
        if !rt.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC)) {
            return false;
        }
        let Some(shape) = b[c].get("shape") else { return false };
        let n = Shp::ints(&shape).map_or(0, |v| v.len() as i64);
        rw.replace_by(op, shape::ConstShapeOp { shape, result: Type::tensor(&[n], Type::Index), ..Default::default() });
        true
    }

    #[rewrite(tensor::CastOp)]
    fn shape_of_cast_extent_tensor<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        let Some(d) = ty.dims().filter(|d| d.len() == 1) else { return false };
        let Some(s) = b.def_of::<shape::ShapeOfOp>(b[op].operands()[0]) else { return false };
        let arg = b[s].operands()[0];
        let (Type::Shaped(at), Some(ad)) = (&b[arg].ty, b[arg].ty.dims()) else { return false };
        if at.kind != ShapedKind::Tensor || (d[0] != Dim::DYNAMIC && d[0] != ad.len() as i64) {
            return false;
        }
        rw.replace_by(op, shape::ShapeOfOp { arg, arg_ty: rw.body[arg].ty.clone(), result: ty, ..Default::default() });
        true
    }

    #[rewrite(tensor::ExtractOp, benefit = 2)]
    fn extract_from_shape_of_extent_tensor<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = b.def_of::<shape::ShapeOfOp>(b[op].operands()[0]) else { return false };
        let Some(&i) = b[op].operands().get(1) else { return false };
        let arg = b[s].operands()[0];
        if !matches!(&b[arg].ty, Type::Shaped(sh) if sh.kind == mlirformat::ShapedKind::Tensor) {
            return false;
        }
        rw.replace_by(op, tensor::DimOp { source: arg, index: i, source_ty: rw.body[arg].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
        true
    }
