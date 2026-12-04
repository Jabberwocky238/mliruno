//! What shape's folds and canonicalization patterns share (upstream `Shape.cpp`,
//! `ShapeCanonicalization.td`): the shape types, constant shapes and sizes, operands that repeat or
//! are empty, casts that lose a static extent; the folds; the constants; the patterns shape adds to
//! tensor's ops

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, At, Attribute, Const, Contains, Dim, OpId, Registry, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, shape, tensor};

use crate::rewrite::{FoldResult, Folded, Materialize, Operands, Pattern, Rewriter};

/// What shape's folds and patterns ask of a registry: shape's ops they read and make, tensor's and
/// arith's they read and make
pub(super) trait ShapeRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<shape::ShapeOfOp<'a>>
    + Contains<shape::ConstShapeOp<'a>>
    + Contains<shape::ConstSizeOp<'a>>
    + Contains<shape::ConstWitnessOp<'a>>
    + Contains<shape::BroadcastOp<'a>>
    + Contains<shape::AssumingOp<'a>>
    + Contains<shape::AssumingAllOp<'a>>
    + Contains<shape::AssumingYieldOp<'a>>
    + Contains<shape::CstrBroadcastableOp<'a>>
    + Contains<shape::CstrEqOp<'a>>
    + Contains<shape::IndexToSizeOp<'a>>
    + Contains<shape::SizeToIndexOp<'a>>
    + Contains<shape::IsBroadcastableOp<'a>>
    + Contains<shape::RankOp<'a>>
    + Contains<shape::FromExtentTensorOp<'a>>
    + Contains<tensor::CastOp<'a>>
    + Contains<tensor::ExtractOp<'a>>
    + Contains<tensor::DimOp<'a>>
    + Contains<tensor::ReshapeOp<'a>>
    + Contains<arith::Constant<'a>>
    + Contains<arith::IndexCast<'a>>
{
}

impl<'a, O> ShapeRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<shape::ShapeOfOp<'a>>
        + Contains<shape::ConstShapeOp<'a>>
        + Contains<shape::ConstSizeOp<'a>>
        + Contains<shape::ConstWitnessOp<'a>>
        + Contains<shape::BroadcastOp<'a>>
        + Contains<shape::AssumingOp<'a>>
        + Contains<shape::AssumingAllOp<'a>>
        + Contains<shape::AssumingYieldOp<'a>>
        + Contains<shape::CstrBroadcastableOp<'a>>
        + Contains<shape::CstrEqOp<'a>>
        + Contains<shape::IndexToSizeOp<'a>>
        + Contains<shape::SizeToIndexOp<'a>>
        + Contains<shape::IsBroadcastableOp<'a>>
        + Contains<shape::RankOp<'a>>
        + Contains<shape::FromExtentTensorOp<'a>>
        + Contains<tensor::CastOp<'a>>
        + Contains<tensor::ExtractOp<'a>>
        + Contains<tensor::DimOp<'a>>
        + Contains<tensor::ReshapeOp<'a>>
        + Contains<arith::Constant<'a>>
    + Contains<arith::IndexCast<'a>>
{
}

pub(super) struct Shp;

impl Shp {
    pub(super) fn is(t: &Type<'_>, name: &str) -> bool {
        matches!(t, Type::Extended(e) if e.name.strip_prefix("shape.") == Some(name) && e.body.is_none())
    }

    pub(super) fn extent_tensor(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.as_ref().is_some_and(|d| d.len() == 1) && *s.elem == Type::Index)
    }

    pub(super) fn index_tensor<'a>(v: &[i64]) -> Attribute<'a> {
        let values = v.iter().map(|x| Scalar::Int(ApInt::new(64, i128::from(*x)))).collect();
        Const { ty: Type::tensor(&[v.len() as i64], Type::Index), values, elements: true }.into()
    }

    pub(super) fn index<'a>(v: i64) -> Attribute<'a> {
        Const::int(ApInt::new(64, i128::from(v)), Type::Index).into()
    }

    pub(super) fn ints(a: &Attribute<'_>) -> Option<Vec<i64>> {
        let c = Const::try_from(a).ok().filter(|c| c.elements)?;
        let n = c.ty.element_count()?;
        (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i64)).collect()
    }

    pub(super) fn int(a: &Attribute<'_>) -> Option<i64> {
        Const::try_from(a).ok().filter(|c| !c.elements)?.as_int().map(|x| x.signed() as i64)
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

/// The value of a constant-like op defining `v` (a shape, size, witness or arith constant)
pub(super) fn constant_of<'a, O: ShapeRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    let d = ssa.defining_op(v)?;
    if let Some(c) = ssa.get::<shape::ConstShapeOp<'a>>(d) {
        return Some(c.shape.clone());
    }
    if let Some(c) = ssa.get::<arith::Constant<'a>>(d) {
        return Some(c.value.clone());
    }
    if ssa.is::<shape::ConstSizeOp<'a>>(d) || ssa.is::<shape::ConstWitnessOp<'a>>(d) {
        return mlirformat::Registry::prop(ssa.op(d), if ssa.is::<shape::ConstSizeOp<'a>>(d) { "value" } else { "passing" });
    }
    None
}

pub(super) fn shape_vec<'a, O: ShapeRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Vec<i64>> {
    if let Some(s) = def_of::<O, shape::ShapeOfOp<'a>>(ssa, v) {
        return ssa.value_type(ssa.operand(s, 0)).dims();
    }
    Shp::ints(&constant_of(ssa, v)?)
}

pub(super) fn shape_const_index<'a, O: ShapeRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    let d = ssa.defining_op(v)?;
    if ssa.is::<shape::ConstSizeOp<'a>>(d) || ssa.is::<arith::Constant<'a>>(d) { Shp::int(&prop(ssa, d, "value")?) } else { None }
}

pub(super) fn replace_by<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: (T, mlircontext::OperationState<'a>)) -> OpId {
    rw.replace_with(op, new.0, new.1)
}

pub(super) fn put<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, new: (T, mlircontext::OperationState<'a>)) -> ValueId {
    rw.put(new.0, new.1)
}

/// The operands of `op` (an op whose operands are one variadic group) without repeats, in place
pub(super) fn remove_duplicate_operands<'a, O: ShapeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let mut unique: Vec<ValueId> = Vec::new();
    for v in b.operands(op) {
        if !unique.contains(v) {
            unique.push(*v);
        }
    }
    if unique.len() == b.operands(op).len() {
        return false;
    }
    rw.modify(op, |ssa| ssa.set_operand_group(op, 0, &unique));
    true
}

/// The operands of `op` (one variadic group) without the empty shapes, in place; all empty: an
/// empty constant shape in its place
pub(super) fn remove_empty_shape_operands<'a, O: ShapeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let empty = |v: &ValueId| {
        b.value_type(*v).dims().is_some_and(|d| d.first() == Some(&0)) && matches!(b.value_type(*v), Type::Shaped(_))
            || def_of::<O, shape::ConstShapeOp<'a>>(b, *v).and_then(|c| b.get::<shape::ConstShapeOp<'a>>(c)).and_then(|c| Shp::ints(&c.shape)).is_some_and(|s| s.is_empty())
    };
    let kept: Vec<ValueId> = b.operands(op).iter().copied().filter(|v| !empty(v)).collect();
    if kept.is_empty() {
        let rt = b.value_type(b.result(op, 0)).clone();
        let state = shape::ConstShapeOp::state(shape::ConstShapeOpParts { result: rt }, Vec::new(), None);
        rw.replace_with(op, shape::ConstShapeOp { shape: Shp::index_tensor(&[]), ..Default::default() }, state);
        return true;
    }
    if kept.len() == b.operands(op).len() {
        return false;
    }
    rw.modify(op, |ssa| ssa.set_operand_group(op, 0, &kept));
    true
}

/// The operands of `op` that are `tensor.cast`s to a dynamic extent taken from before the cast
pub(super) fn skip_lossy_casts<'a, O: ShapeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let mut changes = Vec::new();
    for (i, v) in b.operands(op).iter().enumerate() {
        if let Some(c) = def_of::<O, tensor::CastOp<'a>>(b, *v)
            && b.value_type(*v).dims().is_some_and(|d| d.first() == Some(&Dim::DYNAMIC))
        {
            changes.push((i, b.operand(c, 0)));
        }
    }
    if changes.is_empty() {
        return false;
    }
    for (i, v) in changes {
        rw.set_operand(op, i, v);
    }
    true
}

/// `op` (a `shape.assuming`) replaced by its body, inlined where it was
pub(super) fn inline_assuming<'a, O: ShapeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    let b = rw.ssa();
    let before = b.parent_block(op).expect("placed");
    let region = b.region(op, 0);
    let inner = b.blocks(region)[0];
    let yield_op = b.last_op(inner).expect("terminated");
    let values = b.operands(yield_op).to_vec();
    rw.inline_block(inner, At::Before(op), &[]);
    rw.replace_op(op, &values);
    rw.erase_op(yield_op);
    let _ = before;
}

/// The shape ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShapeFold {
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

pub(super) fn fold<'a, O: ShapeRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>, kind: ShapeFold) -> FoldResult<'a> {
    let attr = |a: Attribute<'a>| Folded::Attr(a).into();
    let ints = |k: usize| c.get(k).cloned().flatten().and_then(|a| Shp::ints(&a));
    let int = |k: usize| c.get(k).cloned().flatten().and_then(|a| Shp::int(&a));
    let ops = b.operands(op).to_vec();
    let Some(rt) = b.results(op).first().map(|r| b.value_type(*r).clone()) else { return FoldResult::Failed };
    match kind {
        ShapeFold::Any => c.last().cloned().flatten().map_or(FoldResult::Failed, attr),
        ShapeFold::Add | ShapeFold::Mul | ShapeFold::Div => {
            if kind == ShapeFold::Add && constant_of(b, ops[1]).and_then(|a| Shp::int(&a)) == Some(0) {
                return Folded::Value(ops[0]).into();
            }
            if kind == ShapeFold::Add
                && let Some(p) = c.iter().flatten().find(|a| a.is_poison())
            {
                return attr(p.clone());
            }
            let (Some(l), Some(r)) = (int(0), int(1)) else { return FoldResult::Failed };
            match kind {
                ShapeFold::Add => attr(Shp::index(l.wrapping_add(r))),
                ShapeFold::Mul => attr(Shp::index(l.wrapping_mul(r))),
                _ if r == 0 => FoldResult::Failed,
                _ => {
                    let (q, rem) = (l.wrapping_div(r), l.wrapping_rem(r));
                    attr(Shp::index(if q < 0 && rem != 0 { q - 1 } else { q }))
                }
            }
        }
        ShapeFold::AssumingAll => {
            for idx in (0..ops.len()).rev() {
                let Some(a) = c[idx].clone() else { return FoldResult::Failed };
                // the operand dropped in place: assuming_all has the one variadic group
                let mut rest = b.operands(op).to_vec();
                rest.remove(idx);
                b.set_operand_group(op, 0, &rest);
                if a == Attribute::Bool(false) {
                    return attr(a);
                }
            }
            attr(Attribute::Bool(true))
        }
        ShapeFold::Broadcast => {
            if ops.len() == 1 {
                return if *b.value_type(ops[0]) == rt { Folded::Value(ops[0]).into() } else { FoldResult::Failed };
            }
            let Some(mut res) = ints(0) else { return FoldResult::Failed };
            for k in 1..ops.len() {
                let Some(next) = ints(k) else { return FoldResult::Failed };
                let Some(r) = crate::analysis::Broadcast::shape(&res, &next) else { return FoldResult::Failed };
                res = r;
            }
            attr(Shp::index_tensor(&res))
        }
        ShapeFold::Concat => {
            let (Some(mut l), Some(r)) = (ints(0), ints(1)) else { return FoldResult::Failed };
            l.extend(r);
            attr(Shp::index_tensor(&l))
        }
        ShapeFold::ConstShape => prop(b, op, "shape").map_or(FoldResult::Failed, attr),
        ShapeFold::ConstSize => prop(b, op, "value").map_or(FoldResult::Failed, attr),
        ShapeFold::ConstWitness => prop(b, op, "passing").map_or(FoldResult::Failed, attr),
        ShapeFold::CstrBroadcastable => {
            let non_scalars = c.iter().filter(|a| a.as_ref().is_none_or(|a| Shp::ints(a).is_none_or(|v| !v.is_empty()))).count();
            if non_scalars <= 1 {
                return attr(Attribute::Bool(true));
            }
            let consts: Option<Vec<Vec<i64>>> = (0..ops.len()).map(ints).collect();
            if consts.is_some_and(|e| crate::analysis::Broadcast::known(&e)) {
                return attr(Attribute::Bool(true));
            }
            let vecs: Option<Vec<Vec<i64>>> = ops.iter().map(|v| shape_vec(b, *v)).collect();
            if vecs.is_some_and(|e| crate::analysis::Broadcast::known(&e)) {
                return attr(Attribute::Bool(true));
            }
            FoldResult::Failed
        }
        ShapeFold::CstrEq => {
            let all: Option<Vec<Vec<i64>>> = (0..ops.len()).map(ints).collect();
            match all {
                Some(v) if v.windows(2).all(|w| w[0] == w[1]) => attr(Attribute::Bool(true)),
                _ => FoldResult::Failed,
            }
        }
        ShapeFold::CstrRequire | ShapeFold::IndexToSize | ShapeFold::SizeToIndex => c[0].clone().map_or(FoldResult::Failed, attr),
        ShapeFold::Dim => {
            let Some(dims) = b.value_type(ops[0]).dims() else { return FoldResult::Failed };
            let Some(i) = shape_const_index(b, ops[1]) else { return FoldResult::Failed };
            match usize::try_from(i).ok().and_then(|i| dims.get(i)) {
                Some(&d) if d != Dim::DYNAMIC => attr(Shp::index(d)),
                _ => FoldResult::Failed,
            }
        }
        ShapeFold::ShapeEq => {
            if !ops.is_empty() && c[0].is_none() {
                return FoldResult::Failed;
            }
            let Some(all) = (0..ops.len()).map(ints).collect::<Option<Vec<_>>>() else { return FoldResult::Failed };
            attr(Attribute::Bool(all.windows(2).all(|w| w[0] == w[1])))
        }
        ShapeFold::FromExtents => match (0..ops.len()).map(int).collect::<Option<Vec<_>>>() {
            Some(v) => attr(Shp::index_tensor(&v)),
            None => FoldResult::Failed,
        },
        ShapeFold::GetExtent => {
            let Some(v) = ints(0) else { return FoldResult::Failed };
            let Some(d) = shape_const_index(b, ops[1]) else { return FoldResult::Failed };
            match usize::try_from(d).ok().and_then(|d| v.get(d)) {
                Some(&e) => attr(Shp::index(e)),
                None => FoldResult::Failed,
            }
        }
        ShapeFold::IsBroadcastable if ops.len() < 2 => attr(Attribute::Bool(true)),
        ShapeFold::Rank => ints(0).map_or(FoldResult::Failed, |v| attr(Shp::index(v.len() as i64))),
        ShapeFold::NumElements => ints(0).map_or(FoldResult::Failed, |v| attr(Shp::index(v.iter().fold(1i64, |p, x| p.wrapping_mul(*x))))),
        ShapeFold::Max | ShapeFold::Min if ops[0] == ops[1] => Folded::Value(ops[0]).into(),
        ShapeFold::SplitAt => {
            let (Some(v), Some(mut at)) = (ints(0), int(1)) else { return FoldResult::Failed };
            let rank = v.len() as i64;
            if -rank > at || at > rank {
                return FoldResult::Failed;
            }
            if at < 0 {
                at += rank;
            }
            let (l, r) = v.split_at(at as usize);
            FoldResult::Results(vec![Folded::Attr(Shp::index_tensor(l)), Folded::Attr(Shp::index_tensor(r))])
        }
        ShapeFold::ToExtentTensor => ints(0).map_or(FoldResult::Failed, |v| attr(Shp::index_tensor(&v))),
        _ => FoldResult::Failed,
    }
}

/// shape's constants (upstream `ShapeDialect::materializeConstant`): a constant shape, size or
/// witness of the type, arith's otherwise
pub struct ShapeConstants;

impl<'a, O: ShapeRegistry<'a>> Materialize<'a, O> for ShapeConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let res = ty.clone();
        if Shp::is(ty, "shape") || Shp::extent_tensor(ty) {
            return Some(r.put(shape::ConstShapeOp { shape: value.clone(), ..Default::default() }, shape::ConstShapeOp::state(shape::ConstShapeOpParts { result: res }, Vec::new(), None)));
        }
        if Shp::is(ty, "size") {
            return Some(r.put(shape::ConstSizeOp { value: value.clone(), ..Default::default() }, shape::ConstSizeOp::state(shape::ConstSizeOpParts { result: res }, Vec::new(), None)));
        }
        if Shp::is(ty, "witness") {
            return Some(r.put(shape::ConstWitnessOp { passing: value.clone(), ..Default::default() }, shape::ConstWitnessOp::state(shape::ConstWitnessOpParts { result: res }, Vec::new(), None)));
        }
        <crate::dialects::arith::ArithConstants as Materialize<'a, O>>::materialize(r, value, ty)
    }
}


// ---- the patterns shape adds to tensor's ops ----

/// `TensorCastConstShape` (upstream's canonicalization pattern of the name)
pub struct TensorCastConstShape;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for TensorCastConstShape {
    const NAME: &'static str = "TensorCastConstShape";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(c) = def_of::<O, shape::ConstShapeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let rt = b.value_type(b.result(op, 0));
        if !rt.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC)) {
            return false;
        }
        let Some(shape) = prop(b, c, "shape") else { return false };
        let n = Shp::ints(&shape).map_or(0, |v| v.len() as i64);
        replace_by(rw, op, (shape::ConstShapeOp { shape, ..Default::default() }, shape::ConstShapeOp::state(shape::ConstShapeOpParts { result: Type::tensor(&[n], Type::Index) }, Vec::new(), None)));
        true
    }
}

/// `ShapeOfCastExtentTensor` (upstream's canonicalization pattern of the name)
pub struct ShapeOfCastExtentTensor;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for ShapeOfCastExtentTensor {
    const NAME: &'static str = "ShapeOfCastExtentTensor";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ty = b.value_type(b.result(op, 0)).clone();
        let Some(d) = ty.dims().filter(|d| d.len() == 1) else { return false };
        let Some(s) = def_of::<O, shape::ShapeOfOp<'a>>(b, b.operand(op, 0)) else { return false };
        let arg = b.operand(s, 0);
        let (Type::Shaped(at), Some(ad)) = (b.value_type(arg), b.value_type(arg).dims()) else { return false };
        if at.kind != ShapedKind::Tensor || (d[0] != Dim::DYNAMIC && d[0] != ad.len() as i64) {
            return false;
        }
        { let new__ = (shape::ShapeOfOp { ..Default::default() }, shape::ShapeOfOp::state(shape::ShapeOfOpParts { arg, arg_ty: rw.ssa().value_type(arg).clone(), result: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `ExtractFromShapeOfExtentTensor` (upstream's canonicalization pattern of the name)
pub struct ExtractFromShapeOfExtentTensor;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for ExtractFromShapeOfExtentTensor {
    const NAME: &'static str = "ExtractFromShapeOfExtentTensor";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = def_of::<O, shape::ShapeOfOp<'a>>(b, b.operand(op, 0)) else { return false };
        let Some(&i) = b.operands(op).to_vec().get(1) else { return false };
        let arg = b.operand(s, 0);
        if !matches!(b.value_type(arg), Type::Shaped(sh) if sh.kind == ShapedKind::Tensor) {
            return false;
        }
        { let new__ = (tensor::DimOp { ..Default::default() }, tensor::DimOp::state(tensor::DimOpParts { source: arg, index: i, source_ty: rw.ssa().value_type(arg).clone(), index_ty: Type::Index, result: Type::Index }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
