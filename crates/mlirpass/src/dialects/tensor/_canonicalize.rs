//! What tensor's folds and canonicalization patterns share (upstream `TensorOps.cpp`): tensor
//! types, casts that fold, the fold of each op (by kind), the slice ops' constant and cast
//! patterns, pads made anew

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Const, Contains, Def, Dim, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{affine, arith, scf, tensor, Ofr};

pub(super) use super::super::_reshape::{fold_reshape, reassociation, ComposeCollapseOfCollapse, ComposeCollapseOfExpand, ComposeExpandOfCollapse, ComposeExpandOfExpand, Reassoc, Reshape, TensorShapes};
pub(super) use super::super::_slice::{extract_slice, ofr_fold_list, ofr_in_bounds, ofr_int, ofr_mixed, ofr_parts, replace_insert_like, slice_lists, SliceRegistry};
use crate::rewrite::{FoldResult, Folded, Operands, Rewriter};

/// What tensor's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait TensorRegistry<'a>:
    SliceRegistry<'a>
    + Contains<affine::Apply<'a>>
    + Contains<arith::IndexCast<'a>>
    + Contains<arith::MulI<'a>>
    + Contains<scf::InParallelOp<'a>>
    + Contains<tensor::BitcastOp<'a>>
    + Contains<tensor::CastOp<'a>>
    + Contains<tensor::CollapseShapeOp<'a>>
    + Contains<tensor::ConcatOp<'a>>
    + Contains<tensor::EmptyOp<'a>>
    + Contains<tensor::ExpandShapeOp<'a>>
    + Contains<tensor::ExtractOp<'a>>
    + Contains<tensor::FromElementsOp<'a>>
    + Contains<tensor::GatherOp<'a>>
    + Contains<tensor::GenerateOp<'a>>
    + Contains<tensor::InsertOp<'a>>
    + Contains<tensor::PadOp<'a>>
    + Contains<tensor::RankOp<'a>>
    + Contains<tensor::ReshapeOp<'a>>
    + Contains<tensor::SplatOp<'a>>
    + Contains<tensor::YieldOp<'a>>
{
}

impl<'a, O> TensorRegistry<'a> for O where
    O: SliceRegistry<'a>
        + Contains<affine::Apply<'a>>
        + Contains<arith::IndexCast<'a>>
        + Contains<arith::MulI<'a>>
        + Contains<scf::InParallelOp<'a>>
        + Contains<tensor::BitcastOp<'a>>
        + Contains<tensor::CastOp<'a>>
        + Contains<tensor::CollapseShapeOp<'a>>
        + Contains<tensor::ConcatOp<'a>>
        + Contains<tensor::EmptyOp<'a>>
        + Contains<tensor::ExpandShapeOp<'a>>
        + Contains<tensor::ExtractOp<'a>>
        + Contains<tensor::FromElementsOp<'a>>
        + Contains<tensor::GatherOp<'a>>
        + Contains<tensor::GenerateOp<'a>>
        + Contains<tensor::InsertOp<'a>>
        + Contains<tensor::PadOp<'a>>
        + Contains<tensor::RankOp<'a>>
        + Contains<tensor::ReshapeOp<'a>>
        + Contains<tensor::SplatOp<'a>>
        + Contains<tensor::YieldOp<'a>>
{
}

pub(super) fn def_of<O: mlircontext::Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

pub(super) fn result_ty<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
    ssa.value_type(ssa.result(op, 0)).clone()
}

pub(super) fn types<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// The dense i64 array property `name` of `op`
pub(super) fn dense_i64<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Vec<i64> {
    prop(ssa, op, name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
}

/// The constant value of the `arith.constant` defining `v`
pub(super) fn constant_of<'a, O: TensorRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    Some(ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?.value.clone())
}

/// Tensor types
pub(super) struct Tn;

impl Tn {
    pub(super) fn ranked<'x, 'a>(t: &'x Type<'a>) -> Option<&'x Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some() => Some(s),
            _ => None,
        }
    }

    pub(super) fn tensor<'a>(dims: &[i64], elem: Type<'a>, extras: Vec<Attribute<'a>>) -> Type<'a> {
        let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: elem.into(), extras }))
    }

    pub(super) fn with_dims<'a>(t: &Shaped<'a>, dims: &[i64]) -> Type<'a> {
        Self::tensor(dims, (*t.elem).clone(), t.extras.clone())
    }

    pub(super) fn static_shape(t: &Type<'_>) -> bool {
        t.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC))
    }

    pub(super) fn join<'a>(one: &Type<'a>, two: &Type<'a>) -> Option<Type<'a>> {
        let (Some(a), Some(b)) = (one.dims(), two.dims()) else {
            return Some(if one.dims().is_none() { two.clone() } else { one.clone() });
        };
        if a.len() != b.len() {
            return None;
        }
        let mut join = Vec::new();
        for (x, y) in a.iter().zip(&b) {
            join.push(match (*x, *y) {
                (Dim::DYNAMIC, y) => y,
                (x, Dim::DYNAMIC) => x,
                (x, y) if x == y => x,
                _ => return None,
            });
        }
        Some(Self::tensor(&join, one.element_type().clone(), Vec::new()))
    }

    pub(super) fn rank_reduction_mask(orig: &[i64], reduced: &[i64], match_dynamic: bool) -> Option<Vec<usize>> {
        let mut unused = Vec::new();
        let mut j = 0;
        for (i, o) in orig.iter().enumerate() {
            if match_dynamic && j < reduced.len() && *o != 1 && (reduced[j] == Dim::DYNAMIC || *o == Dim::DYNAMIC) {
                j += 1;
                continue;
            }
            if j < reduced.len() && *o == reduced[j] {
                j += 1;
                continue;
            }
            unused.push(i);
            if *o != 1 {
                return None;
            }
        }
        (j == reduced.len()).then_some(unused)
    }

    pub(super) fn rank_reduced(orig: &Type<'_>, cand: &Type<'_>) -> bool {
        let (Some(o), Some(c)) = (orig.dims(), cand.dims()) else { return false };
        o.len() >= c.len() && Self::rank_reduction_mask(&o, &c, false).is_some() && orig.element_type() == cand.element_type()
    }

    pub(super) fn slice_type<'a>(src: &Shaped<'a>, sizes: &[Ofr]) -> Type<'a> {
        let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        Self::with_dims(src, &dims)
    }

    fn slice_type_dropping<'a>(src: &Shaped<'a>, original: &[Ofr], sizes: &[Ofr], result: &Type<'a>) -> Type<'a> {
        let inferred = Self::slice_type(src, sizes);
        let (shape, rshape) = (inferred.dims().unwrap_or_default(), result.dims().unwrap_or_default());
        let mut at = rshape.len();
        let mut keep = vec![true; original.len()];
        for (i, o) in original.iter().enumerate().rev() {
            let unit = matches!(o, Ofr::C(1));
            if at == 0 {
                keep[i] = false;
                continue;
            }
            if !unit || rshape[at - 1] == 1 {
                at -= 1;
                continue;
            }
            keep[i] = false;
        }
        let kept: Vec<i64> = shape.iter().zip(&keep).filter(|(_, k)| **k).map(|(d, _)| *d).collect();
        if kept.len() == shape.len() {
            return inferred;
        }
        Self::tensor(&kept, (*src.elem).clone(), src.extras.iter().filter(|x| !x.is_layout()).cloned().collect())
    }

    fn rank_reduced_slice_type<'a>(rank: usize, src: &Shaped<'a>, sizes: &[Ofr]) -> Type<'a> {
        let inferred = Self::slice_type(src, sizes);
        let shape = inferred.dims().unwrap_or_default();
        if shape.len() <= rank {
            return inferred;
        }
        let mut drop = shape.len() - rank;
        let mut kept = Vec::new();
        for d in &shape {
            if *d == 1 && drop > 0 {
                drop -= 1;
                continue;
            }
            kept.push(*d);
        }
        Self::tensor(&kept, (*src.elem).clone(), Vec::new())
    }

    pub(super) fn pad_type<'a>(src: &Shaped<'a>, low: &[i64], high: &[i64], result: &[i64]) -> Option<Type<'a>> {
        let dims = Type::Shaped(alloc::boxed::Box::new(src.clone())).dims()?;
        if low.len() != dims.len() || high.len() != dims.len() || (!result.is_empty() && result.len() != dims.len()) {
            return None;
        }
        let shape: Vec<i64> = (0..dims.len())
            .map(|i| if dims[i] == Dim::DYNAMIC || low[i] == Dim::DYNAMIC || high[i] == Dim::DYNAMIC { if result.is_empty() { Dim::DYNAMIC } else { result[i] } } else { dims[i] + low[i] + high[i] })
            .collect();
        Some(Self::tensor(&shape, (*src.elem).clone(), Vec::new()))
    }

    pub(super) fn collapsed_type<'a>(src: &Shaped<'a>, r: &Reassoc) -> Type<'a> {
        let dims = Type::Shaped(alloc::boxed::Box::new(src.clone())).dims().unwrap_or_default();
        let mut at = 0;
        let mut shape = Vec::new();
        for g in r {
            let band = &dims[at..at + g.len()];
            shape.push(if band.contains(&Dim::DYNAMIC) { Dim::DYNAMIC } else { band.iter().product() });
            at += g.len();
        }
        Self::tensor(&shape, (*src.elem).clone(), Vec::new())
    }
}

/// Whether casting `source` to `target` keeps every static dim (upstream
/// `tensor::preservesStaticInformation`)
pub(super) fn preserves_static(source: &Type<'_>, target: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(t)) = (source, target) else { return false };
    let (Some(ss), Some(ts)) = (&s.shape, &t.shape) else { return false };
    s.kind == ShapedKind::Tensor && t.kind == s.kind && s.elem == t.elem && s.extras == t.extras && ss.len() == ts.len() && !ss.iter().zip(ts).any(|(a, b)| matches!(a, Dim::Static(_)) && !matches!(b, Dim::Static(_)))
}

pub(super) fn is_const_index<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> bool {
    matches!(constant_of(b, v), Some(Attribute::Int { ty: Some(Type::Index), .. }))
}

/// The mixed low and high padding of `tensor.pad` `op`, constant operands folded in
pub(super) fn pad_lists<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> [Vec<Ofr>; 2] {
    let Some(p) = b.get::<tensor::PadOp<'a>>(op) else { return Default::default() };
    let fold = |o: Ofr| ofr_int(b, o).map_or(o, Ofr::C);
    let list = |st: &Attribute<'_>, dy: &[ValueId]| ofr_mixed(&st.dense_values().unwrap_or_default(), dy).into_iter().map(fold).collect();
    [list(&p.static_low, tensor::PadOp::low(b, op)), list(&p.static_high, tensor::PadOp::high(b, op))]
}

pub(super) fn nofold<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, pad: OpId) -> bool {
    b.get::<tensor::PadOp<'a>>(pad).is_some_and(|p| p.nofold)
}

fn identity_slice<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, op: OpId, shape: &[i64]) -> bool {
    let Some([o, s, t]) = slice_lists(b, op) else { return false };
    o.iter().all(|x| ofr_int(b, *x) == Some(0)) && s.iter().zip(shape).all(|(x, d)| ofr_int(b, *x) == Some(*d)) && t.iter().all(|x| ofr_int(b, *x) == Some(1))
}

fn cast_into_consumer<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, cast: OpId) -> bool {
    preserves_static(b.value_type(b.result(cast, 0)), b.value_type(b.operand(cast, 0)))
}

pub(super) fn cast_into_producer<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, cast: OpId) -> bool {
    preserves_static(b.value_type(b.operand(cast, 0)), b.value_type(b.result(cast, 0)))
}

/// The `tensor.cast` defining `v` when it can fold into its consumer
pub(super) fn foldable_cast<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
    def_of::<O, tensor::CastOp<'a>>(b, v).filter(|c| cast_into_consumer(b, *c))
}

/// `ty` with the dynamic dims whose sizes in `dynamic` are constants made static, and the sizes
/// still dynamic
pub(super) fn static_dims<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, ty: &Type<'a>, dynamic: &[ValueId]) -> (Type<'a>, Vec<ValueId>) {
    let Some(s) = Tn::ranked(ty) else { return (ty.clone(), dynamic.to_vec()) };
    let mut dims = ty.dims().unwrap_or_default();
    let mut kept = Vec::new();
    let mut it = dynamic.iter();
    for d in dims.iter_mut() {
        if *d != Dim::DYNAMIC {
            continue;
        }
        let v = *it.next().expect("one per dynamic dim");
        match ofr_int(b, Ofr::V(v)) {
            Some(c) if c >= 0 => *d = c,
            _ => kept.push(v),
        }
    }
    (Tn::with_dims(s, &dims), kept)
}

/// The value `tensor.pad` `pad` pads with, when it is the same everywhere: a constant, or a value
/// from outside its region
pub(super) fn constant_padding<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, pad: OpId) -> Option<ValueId> {
    let block = *b.blocks(b.region(pad, 0)).first()?;
    let y = b.last_op(block)?;
    if !b.is::<tensor::YieldOp<'a>>(y) {
        return None;
    }
    let v = b.operand(y, 0);
    if constant_of(b, v).is_some() {
        return Some(v);
    }
    match b.def(v) {
        Def::Result(d, _) if b.parent_block(d) == Some(block) => None,
        Def::Arg(k, _) if k == block => None,
        _ => Some(v),
    }
}

fn reshape_constant<'a>(c: Option<&Attribute<'a>>, ty: &Type<'a>) -> Option<Attribute<'a>> {
    let c = Const::try_from(c?).ok().filter(|c| c.elements && c.is_splat())?;
    Tn::static_shape(ty).then(|| Const { ty: ty.clone(), ..c }.into())
}

/// A `tensor.cast` of `v` to `ty`, at the insertion point
pub(super) fn tensor_cast<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, ty: Type<'a>) -> ValueId {
    let parts = tensor::CastOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), dest: ty };
    rw.put(tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), None))
}

/// `op` replaced by a `tensor.cast` of `v` to `ty`
pub(super) fn replace_with_cast<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, v: ValueId, ty: Type<'a>) {
    let parts = tensor::CastOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), dest: ty };
    rw.replace_with(op, tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), None));
}

/// A `tensor.pad` like `pad` (its `nofold`, its discardable attributes), of `src` padded by
/// `low` and `high` to type `ty`, at the insertion point, with `pad`'s region moved into it
pub(super) fn new_pad<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, pad: OpId, src: ValueId, low: &[Ofr], high: &[Ofr], ty: Type<'a>) -> ValueId {
    let b = rw.ssa();
    let nofold = nofold(b, pad);
    let ((lo, static_low), (hi, static_high)) = (ofr_parts(low), ofr_parts(high));
    let region = b.region(pad, 0);
    let attrs = b.attrs(pad).to_vec();
    // the region of the parts: state makes it empty whatever id it is given; the old one's
    let parts = tensor::PadOpParts { source: src, low: lo, high: hi, region, source_ty: b.value_type(src).clone(), low_ty: Type::Index, high_ty: Type::Index, result: ty };
    let new = rw.create(tensor::PadOp { static_low, static_high, nofold }, tensor::PadOp::state(parts, attrs, None));
    let into = rw.ssa().region(new, 0);
    rw.inline_region(region, into, 0);
    rw.ssa().result(new, 0)
}

/// The insertion point before `op`, or before its parent when that is an `scf.forall.in_parallel`
fn before_parallel_parent<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    match rw.ssa().parent_op(op).filter(|p| rw.ssa().is::<scf::InParallelOp<'a>>(*p)) {
        Some(p) => rw.set_before(p),
        None => rw.set_before(op),
    }
}

/// `a + b` of two indices, folded when both are constants, else an `affine.apply` of their sum
/// at the insertion point (upstream `makeComposedFoldedAffineApply` of `d0 + d1`)
pub(super) fn add_index<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, a: Ofr, b: Ofr) -> Ofr {
    let (ca, cb) = (ofr_int(rw.ssa(), a), ofr_int(rw.ssa(), b));
    if let (Some(x), Some(y)) = (ca, cb) {
        return Ofr::C(x + y);
    }
    let mut operands = Vec::new();
    let mut expr: Option<AffineExpr> = None;
    let mut constant = 0;
    for (o, c) in [(a, ca), (b, cb)] {
        match (o, c) {
            (_, Some(k)) => constant += k,
            (Ofr::V(v), None) => {
                let d = AffineExpr::Dim(operands.len() as u32);
                operands.push(v);
                expr = Some(match expr {
                    Some(e) => e.add(d),
                    None => d,
                });
            }
            (Ofr::C(k), None) => constant += k,
        }
    }
    let mut e = expr.expect("one value at least");
    if constant != 0 {
        e = e.add(AffineExpr::Const(constant));
    }
    let map = AffineMap { dims: operands.len() as u32, syms: 0, results: vec![e] };
    let parts = affine::ApplyParts { map_operands: operands, operands_ty: Type::Index, result: Type::Index };
    Ofr::V(rw.put(affine::Apply { map: Attribute::from(&map) }, affine::Apply::state(parts, Vec::new(), None)))
}

/// A slice op (`tensor.extract_slice`, `tensor.insert_slice`, `tensor.parallel_insert_slice`,
/// `insert`) with its constant index operands folded into its static lists (upstream
/// `OpWithOffsetSizesAndStridesConstantArgumentFolder`)
pub(super) fn constant_slice_arguments<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, insert: bool) -> bool {
    let b = rw.ssa();
    let Some([mut o, mut s, mut t]) = slice_lists(b, op) else { return false };
    let c1 = ofr_fold_list(b, &mut o, true, false);
    let c2 = ofr_fold_list(b, &mut s, true, false);
    let c3 = ofr_fold_list(b, &mut t, false, insert);
    if !(c1 || c2 || c3) {
        return false;
    }
    let base = b.operand(op, usize::from(insert));
    let Some(bt) = Tn::ranked(b.value_type(base)).cloned() else { return false };
    if !ofr_in_bounds(&b.value_type(base).dims().unwrap_or_default(), &o, &s, &t) {
        return false;
    }
    let lists = [o, s, t];
    if insert {
        let src = b.operand(op, 0);
        let rank = b.value_type(src).dims().map_or(0, |d| d.len());
        let ty = Tn::rank_reduced_slice_type(rank, &bt, &lists[1]);
        let mut to_insert = src;
        if ty != *b.value_type(src) {
            before_parallel_parent(rw, op);
            to_insert = tensor_cast(rw, src, ty);
        }
        let dst = rw.ssa().operand(op, 1);
        rw.set_before(op);
        replace_insert_like(rw, op, to_insert, dst, &lists)
    } else {
        let rt = result_ty(b, op);
        let Some(original) = slice_lists(b, op) else { return false };
        let ty = Tn::slice_type_dropping(&bt, &original[1], &lists[1], &rt);
        rw.set_before(op);
        let mut v = extract_slice(rw, base, &lists, ty.clone());
        if ty != rt {
            v = tensor_cast(rw, v, rt);
        }
        rw.replace_op(op, &[v]);
        true
    }
}

/// An insert (`tensor.insert_slice` / `tensor.parallel_insert_slice`) of or into a cast that can
/// fold, made of the casts' sources (upstream `InsertSliceOpCastFolder`)
pub(super) fn insert_slice_cast<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    if b.operands(op).iter().any(|v| is_const_index(b, *v)) {
        return false;
    }
    let (src0, dst0) = (b.operand(op, 0), b.operand(op, 1));
    let (sc, dc) = (foldable_cast(b, src0).map(|c| b.operand(c, 0)), foldable_cast(b, dst0).map(|c| b.operand(c, 0)));
    if sc.is_none() && dc.is_none() {
        return false;
    }
    let (src, dst) = (sc.unwrap_or(src0), dc.unwrap_or(dst0));
    let (Some(st), Some(dt)) = (Tn::ranked(b.value_type(src)).cloned(), Tn::ranked(b.value_type(dst)).cloned()) else { return false };
    let sdims = b.value_type(src).dims().unwrap_or_default();
    let mut static_sizes = dense_i64(b, op, "static_sizes");
    let Some(mask) = Tn::rank_reduction_mask(&static_sizes, &sdims, true) else { return false };
    let Some([o, mut s, t]) = slice_lists(b, op) else { return false };
    let mut j = 0;
    for (idx, size) in static_sizes.iter_mut().enumerate() {
        if !mask.contains(&idx) && sdims.get(j).is_some_and(|d| *d != Dim::DYNAMIC) {
            s[idx] = Ofr::C(sdims[j]);
            *size = sdims[j];
            j += 1;
        }
    }
    let expected = Tn::with_dims(&dt, &static_sizes);
    if !Tn::rank_reduced(&expected, &Type::Shaped(alloc::boxed::Box::new(st))) {
        return false;
    }
    if !ofr_in_bounds(&b.value_type(dst).dims().unwrap_or_default(), &o, &s, &t) {
        return false;
    }
    let parallel = b.is::<tensor::ParallelInsertSliceOp<'a>>(op);
    let old_dst_ty = b.value_type(dst0).clone();
    let new_dst_ty = b.value_type(dst).clone();
    let lists = [o, s, t];
    rw.set_before(op);
    if parallel || new_dst_ty == old_dst_ty {
        return replace_insert_like(rw, op, src, dst, &lists);
    }
    // an insert into the cast's source, cast back to the old type
    let p = ofr_parts(&lists[0]);
    let (z, t2) = (ofr_parts(&lists[1]), ofr_parts(&lists[2]));
    let parts = tensor::InsertSliceOpParts { source: src, dest: dst, offsets: p.0, sizes: z.0, strides: t2.0, source_ty: rw.ssa().value_type(src).clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: new_dst_ty };
    let v = rw.put(tensor::InsertSliceOp { static_offsets: p.1, static_sizes: z.1, static_strides: t2.1 }, tensor::InsertSliceOp::state(parts, Vec::new(), None));
    let v = tensor_cast(rw, v, old_dst_ty);
    rw.replace_op(op, &[v]);
    true
}

/// An insert of a source less static than the slice it fills gets a cast of its source to the
/// static sizes (upstream `InsertSliceOpSourceCastInserter`)
pub(super) fn insert_slice_source_cast<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let (src, dst) = (b.operand(op, 0), b.operand(op, 1));
    let (Some(st), Some(sd), Some(dd)) = (Tn::ranked(b.value_type(src)).cloned(), b.value_type(src).dims(), b.value_type(dst).dims()) else { return false };
    if sd.len() != dd.len() {
        return false;
    }
    let Some(lists) = slice_lists(b, op) else { return false };
    let mut shape = sd.clone();
    for (i, d) in shape.iter_mut().enumerate() {
        if let Some(c) = ofr_int(b, lists[1][i]) {
            if c < 0 {
                return false;
            }
            *d = c;
        }
    }
    let new_ty = Tn::with_dims(&st, &shape);
    let compatible = sd.iter().zip(&shape).all(|(a, c)| *a == Dim::DYNAMIC || *c == Dim::DYNAMIC || a == c);
    if *b.value_type(src) == new_ty || !preserves_static(b.value_type(src), &new_ty) || !compatible {
        return false;
    }
    before_parallel_parent(rw, op);
    let cast = tensor_cast(rw, src, new_ty);
    rw.set_before(op);
    replace_insert_like(rw, op, cast, dst, &lists)
}

/// `op` (a reshape) of a splat constant replaced by the constant reshaped
pub(super) fn reshape_with_constant<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(c) = constant_of(b, b.operand(op, 0)).and_then(|a| Const::try_from(&a).ok()).filter(|c| c.elements && c.is_splat()) else { return false };
    let ty = result_ty(b, op);
    if !Tn::static_shape(&ty) {
        return false;
    }
    let value = Const { ty: ty.clone(), ..c }.into();
    rw.replace_with(op, arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None));
    true
}

/// `op` (a reshape) of a static `tensor.splat` replaced by a splat of the result type
pub(super) fn reshape_with_splat<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(s) = def_of::<O, tensor::SplatOp<'a>>(b, b.operand(op, 0)) else { return false };
    if !Tn::static_shape(&result_ty(b, s)) {
        return false;
    }
    let (input, aggregate) = (b.operand(s, 0), result_ty(b, op));
    let parts = tensor::SplatOpParts { input, dynamic_sizes: Vec::new(), input_ty: b.value_type(input).clone(), dynamic_sizes_ty: Type::Index, aggregate };
    rw.replace_with(op, tensor::SplatOp::default(), tensor::SplatOp::state(parts, Vec::new(), None));
    true
}

/// `op` (a reshape) of a `tensor.from_elements` replaced by one of the result type
pub(super) fn reshape_with_from_elements<'a, O: TensorRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(fe) = def_of::<O, tensor::FromElementsOp<'a>>(b, b.operand(op, 0)) else { return false };
    let result = result_ty(b, op);
    if !Tn::static_shape(&result) {
        return false;
    }
    let elements = b.operands(fe).to_vec();
    let parts = tensor::FromElementsOpParts { elements_ty: types(b, &elements), elements, result };
    rw.replace_with(op, tensor::FromElementsOp::default(), tensor::FromElementsOp::state(parts, Vec::new(), None));
    true
}

/// The type of a `tensor.concat` of `inputs` along `dim`
pub(super) fn concat_type<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, inputs: &[ValueId], dim: usize) -> Option<Type<'a>> {
    let types: Vec<Vec<i64>> = inputs.iter().map(|v| b.value_type(*v).dims()).collect::<Option<_>>()?;
    let rank = types.first()?.len();
    let mut sizes = vec![Dim::DYNAMIC; rank];
    for (i, s) in sizes.iter_mut().enumerate() {
        if i == dim {
            *s = types.iter().try_fold(0i64, |acc, t| (t[i] != Dim::DYNAMIC).then(|| acc + t[i])).unwrap_or(Dim::DYNAMIC);
            continue;
        }
        for t in &types {
            if *s == Dim::DYNAMIC {
                *s = t[i];
            }
        }
    }
    Some(Tn::tensor(&sizes, b.value_type(inputs[0]).element_type().clone(), Vec::new()))
}

pub(super) fn concat_dim<'a, O: TensorRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> usize {
    match prop(b, op, "dim") {
        Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(0),
        _ => 0,
    }
}

/// The tensor ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TensorFold {
    Concat,
    Dim,
    Extract,
    FromElements,
    Gather,
    Insert,
    Rank,
    Reshape,
    ExpandShape,
    CollapseShape,
    ExtractSlice,
    InsertSlice,
    Pad,
    Splat,
}

pub(super) struct Folder<'b, 'a, O> {
    pub(super) b: &'b mut SSA<'a, O>,
    pub(super) op: OpId,
    pub(super) c: Operands<'b, 'a>,
}

impl<'a, O: TensorRegistry<'a>> Folder<'_, 'a, O> {
    pub(super) fn fold(&mut self, kind: TensorFold) -> FoldResult<'a> {
        let (b, op, c) = (&mut *self.b, self.op, self.c);
        let ops = b.operands(op).to_vec();
        let Some(&res) = b.results(op).first() else { return FoldResult::Failed };
        let rt = b.value_type(res).clone();
        let cst = |i: usize| c.get(i).and_then(Option::as_ref);
        let int = |i: usize| cst(i).and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()).map(|i| i.signed() as i64);
        match kind {
            TensorFold::Concat if ops.len() == 1 && *b.value_type(ops[0]) == rt => Folded::Value(ops[0]).into(),
            TensorFold::Concat => FoldResult::Failed,
            TensorFold::Dim => {
                let Some(i) = int(1) else { return FoldResult::Failed };
                let Some(dims) = Tn::ranked(b.value_type(ops[0])).and_then(|_| b.value_type(ops[0]).dims()) else { return FoldResult::Failed };
                if i < 0 || i as usize >= dims.len() {
                    return FoldResult::Failed;
                }
                if dims[i as usize] != Dim::DYNAMIC {
                    return Folded::Attr(Attribute::index(dims[i as usize])).into();
                }
                if let Some(g) = def_of::<O, tensor::GenerateOp<'a>>(b, ops[0]) {
                    let k = dims[..i as usize].iter().filter(|d| **d == Dim::DYNAMIC).count();
                    return Folded::Value(b.operand(g, k)).into();
                }
                if let Some(s) = def_of::<O, tensor::ExtractSliceOp<'a>>(b, ops[0]) {
                    let src_rank = b.value_type(b.operand(s, 0)).dims().map_or(0, |d| d.len());
                    if src_rank == dims.len()
                        && let Some([_, sizes, _]) = slice_lists(b, s)
                        && let Ofr::V(v) = sizes[i as usize]
                    {
                        return Folded::Value(v).into();
                    }
                }
                match foldable_cast(b, ops[0]) {
                    Some(cast) => {
                        let src = b.operand(cast, 0);
                        b.set_operand(op, 0, src);
                        FoldResult::InPlace
                    }
                    None => FoldResult::Failed,
                }
            }
            TensorFold::Extract => {
                let elements = cst(0).and_then(|a| Const::try_from(a).ok()).filter(|k| k.elements);
                if let Some(k) = elements.as_ref().filter(|k| k.is_splat()) {
                    return Folded::Attr(Const::scalar(k.values[0], k.ty.element_type().clone()).into()).into();
                }
                let mut idx = Vec::new();
                for i in 1..ops.len() {
                    let Some(x) = int(i) else { return FoldResult::Failed };
                    idx.push(x);
                }
                if let Some(fe) = def_of::<O, tensor::FromElementsOp<'a>>(b, ops[0]) {
                    let dims = result_ty(b, fe).dims().unwrap_or_default();
                    let (mut flat, mut stride) = (0i64, 1i64);
                    for i in (0..dims.len()).rev() {
                        flat += idx[i] * stride;
                        stride *= dims[i];
                    }
                    if flat < 0 || flat as usize >= b.operands(fe).len() {
                        return FoldResult::Failed;
                    }
                    return Folded::Value(b.operand(fe, flat as usize)).into();
                }
                if let Some(k) = elements {
                    let dims = k.ty.dims().unwrap_or_default();
                    if idx.len() == dims.len() && idx.iter().zip(&dims).all(|(i, d)| *i >= 0 && i < d) {
                        let flat = idx.iter().zip(&dims).fold(0i64, |acc, (i, d)| acc * d + i);
                        return Folded::Attr(Const::scalar(k.at(flat as usize), k.ty.element_type().clone()).into()).into();
                    }
                }
                if let Some(ins) = def_of::<O, tensor::InsertOp<'a>>(b, ops[0]) {
                    let same = |x: ValueId, y: ValueId| x == y || constant_of(b, x).is_some_and(|a| Some(a) == constant_of(b, y));
                    let ii = &b.operands(ins)[2..];
                    if *b.value_type(b.operand(ins, 0)) == rt && ii.len() == ops.len() - 1 && ii.iter().zip(&ops[1..]).all(|(x, y)| same(*x, *y)) {
                        return Folded::Value(b.operand(ins, 0)).into();
                    }
                }
                FoldResult::Failed
            }
            TensorFold::FromElements => {
                let Some(vals) = (0..ops.len()).map(|i| cst(i).and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).map(|c| c.values[0])).collect::<Option<Vec<_>>>() else { return FoldResult::Failed };
                Folded::Attr(Const { ty: rt, values: vals, elements: true }.into()).into()
            }
            TensorFold::Gather => reshape_constant(cst(0), &rt).map_or(FoldResult::Failed, |a| Folded::Attr(a).into()),
            TensorFold::Insert => {
                let (Some(s), Some(d)) = (cst(0).and_then(|a| Const::try_from(a).ok()), cst(1).and_then(|a| Const::try_from(a).ok())) else { return FoldResult::Failed };
                if d.elements && d.is_splat() && s.values.first() == d.values.first() && d.ty.element_type() == &s.ty {
                    return Folded::Attr(cst(1).cloned().expect("constant")).into();
                }
                FoldResult::Failed
            }
            TensorFold::Rank => match b.value_type(ops[0]).shape() {
                Some(d) => Folded::Attr(Attribute::index(d.len() as i64)).into(),
                None => FoldResult::Failed,
            },
            TensorFold::Reshape => {
                if let Some(a) = reshape_constant(cst(0), &rt) {
                    return Folded::Attr(a).into();
                }
                if let Some(p) = def_of::<O, tensor::ReshapeOp<'a>>(b, ops[0]) {
                    let s = b.operand(p, 0);
                    b.set_operand(op, 0, s);
                    return FoldResult::InPlace;
                }
                let src = ops[0];
                if Tn::ranked(b.value_type(src)).is_none() || *b.value_type(src) != rt {
                    return FoldResult::Failed;
                }
                let dims = rt.dims().unwrap_or_default();
                if dims.len() <= 1 {
                    return Folded::Value(src).into();
                }
                if let Some(fe) = def_of::<O, tensor::FromElementsOp<'a>>(b, ops[1]) {
                    let els = b.operands(fe);
                    let mut noop = dims.len() == els.len();
                    for (id, e) in els.iter().enumerate() {
                        if !noop {
                            break;
                        }
                        if let Some(k) = ofr_int(b, Ofr::V(*e)) {
                            noop &= k == dims[id];
                            continue;
                        }
                        if let Some(d) = def_of::<O, tensor::DimOp<'a>>(b, *e) {
                            noop &= b.operand(d, 0) == src && ofr_int(b, Ofr::V(b.operand(d, 1))) == Some(id as i64);
                            continue;
                        }
                        noop = false;
                    }
                    if noop {
                        return Folded::Value(src).into();
                    }
                }
                FoldResult::Failed
            }
            TensorFold::ExpandShape => fold_reshape::<O, TensorShapes>(b, op, true, cst(0)),
            TensorFold::CollapseShape => fold_reshape::<O, TensorShapes>(b, op, false, cst(0)),
            TensorFold::ExtractSlice => {
                if let Some(a) = reshape_constant(cst(0), &rt) {
                    return Folded::Attr(a).into();
                }
                let src = ops[0];
                if *b.value_type(src) == rt && identity_slice(b, op, &rt.dims().unwrap_or_default()) {
                    return Folded::Value(src).into();
                }
                if let Some(ins) = def_of::<O, tensor::InsertSliceOp<'a>>(b, src)
                    && *b.value_type(b.operand(ins, 0)) == rt
                    && slice_lists(b, ins) == slice_lists(b, op)
                {
                    return Folded::Value(b.operand(ins, 0)).into();
                }
                FoldResult::Failed
            }
            TensorFold::InsertSlice => {
                let (src, dst) = (ops[0], ops[1]);
                if Tn::static_shape(b.value_type(src)) && Tn::static_shape(&rt) && *b.value_type(src) == rt && identity_slice(b, op, &rt.dims().unwrap_or_default()) {
                    return Folded::Value(src).into();
                }
                if let Some(prev) = def_of::<O, tensor::InsertSliceOp<'a>>(b, dst)
                    && b.value_type(b.operand(prev, 0)) == b.value_type(src)
                    && slice_lists(b, prev) == slice_lists(b, op)
                {
                    let d = b.operand(prev, 1);
                    b.set_operand(op, 1, d);
                    return FoldResult::InPlace;
                }
                if let Some(ext) = def_of::<O, tensor::ExtractSliceOp<'a>>(b, src)
                    && b.operand(ext, 0) == dst
                    && slice_lists(b, ext) == slice_lists(b, op)
                {
                    return Folded::Value(b.operand(ext, 0)).into();
                }
                if slice_lists(b, op).is_some_and(|[_, s, _]| s.iter().any(|x| ofr_int(b, *x) == Some(0))) {
                    return Folded::Value(dst).into();
                }
                FoldResult::Failed
            }
            TensorFold::Pad => {
                let src = ops[0];
                if Tn::static_shape(&rt) && rt == *b.value_type(src) && !nofold(b, op) {
                    return Folded::Value(src).into();
                }
                FoldResult::Failed
            }
            TensorFold::Splat => match cst(0) {
                Some(a @ (Attribute::Int { .. } | Attribute::Float { .. })) if Tn::static_shape(&rt) => match Const::try_from(a) {
                    Ok(k) => Folded::Attr(Const::splat(k.values[0], rt).into()).into(),
                    Err(()) => FoldResult::Failed,
                },
                _ => FoldResult::Failed,
            },
        }
    }
}
