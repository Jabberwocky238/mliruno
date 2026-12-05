//! What memref's folds and canonicalization patterns share (upstream `MemRefOps.cpp`): the fold of
//! each op (by kind), memref casts folded into their users, the allocs' patterns, constant globals

use alloc::vec::Vec;
use mlircontext::{AffineMap, At, Attribute, Const, Contains, Def, Dim, OpId, Shaped, Type, ValueId, SSA};
use mlirformat::{arith, memref, Ofr};

pub(super) use super::super::_reshape::{fold_reshape, mixed_output_shape, reassociation, ComposeCollapseOfCollapse, ComposeCollapseOfExpand, ComposeExpandOfCollapse, ComposeExpandOfExpand, MemrefShapes};
pub(super) use super::super::_slice::{ofr_constify, ofr_dropped, ofr_fold_list, ofr_in_bounds, ofr_int, ofr_statics, ofr_subview_type, reinterpret_cast, slice_lists, subview, SliceRegistry};
use crate::analysis::memref_cast_foldable;
use crate::rewrite::{FoldResult, Folded, Rewriter};

/// What memref's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait MemrefRegistry<'a>:
    SliceRegistry<'a>
    + Contains<arith::MulI<'a>>
    + Contains<arith::IndexCast<'a>>
    + Contains<memref::AllocOp<'a>>
    + Contains<memref::AllocaOp<'a>>
    + Contains<memref::AllocaScopeOp<'a>>
    + Contains<memref::AssumeAlignmentOp<'a>>
    + Contains<memref::CastOp<'a>>
    + Contains<memref::CollapseShapeOp<'a>>
    + Contains<memref::CopyOp<'a>>
    + Contains<memref::DeallocOp<'a>>
    + Contains<memref::ExpandShapeOp<'a>>
    + Contains<memref::ExtractStridedMetadataOp<'a>>
    + Contains<memref::GetGlobalOp<'a>>
    + Contains<memref::GlobalOp<'a>>
    + Contains<memref::LoadOp<'a>>
    + Contains<memref::MemorySpaceCastOp<'a>>
    + Contains<memref::PrefetchOp<'a>>
    + Contains<memref::AtomicRMWOp<'a>>
    + Contains<memref::RankOp<'a>>
    + Contains<memref::DimOp<'a>>
    + Contains<memref::ReallocOp<'a>>
    + Contains<memref::ReshapeOp<'a>>
    + Contains<memref::StoreOp<'a>>
    + Contains<memref::TransposeOp<'a>>
    + Contains<memref::ViewOp<'a>>
{
}

impl<'a, O> MemrefRegistry<'a> for O where
    O: SliceRegistry<'a>
        + Contains<arith::MulI<'a>>
        + Contains<arith::IndexCast<'a>>
        + Contains<memref::AllocOp<'a>>
        + Contains<memref::AllocaOp<'a>>
        + Contains<memref::AllocaScopeOp<'a>>
        + Contains<memref::AssumeAlignmentOp<'a>>
        + Contains<memref::CastOp<'a>>
        + Contains<memref::CollapseShapeOp<'a>>
        + Contains<memref::CopyOp<'a>>
        + Contains<memref::DeallocOp<'a>>
        + Contains<memref::ExpandShapeOp<'a>>
        + Contains<memref::ExtractStridedMetadataOp<'a>>
        + Contains<memref::GetGlobalOp<'a>>
        + Contains<memref::GlobalOp<'a>>
        + Contains<memref::LoadOp<'a>>
        + Contains<memref::MemorySpaceCastOp<'a>>
        + Contains<memref::PrefetchOp<'a>>
        + Contains<memref::AtomicRMWOp<'a>>
        + Contains<memref::RankOp<'a>>
        + Contains<memref::DimOp<'a>>
        + Contains<memref::ReallocOp<'a>>
        + Contains<memref::ReshapeOp<'a>>
        + Contains<memref::StoreOp<'a>>
        + Contains<memref::TransposeOp<'a>>
        + Contains<memref::ViewOp<'a>>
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

/// The sizes of `v`'s type, `Dim::DYNAMIC` where dynamic
pub(super) fn dims_of<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Option<Vec<i64>> {
    ssa.value_type(v).dims()
}

fn is_ranked_memref(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == mlircontext::ShapedKind::MemRef && s.shape.is_some())
}

/// `st` with shape `shape`
pub(super) fn with_shape<'a>(st: &Shaped<'a>, shape: Vec<Dim>) -> Type<'a> {
    Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape), ..st.clone() }))
}

/// `op` replaced by a `memref.cast` of `src` to `dest`
pub(super) fn replace_by_cast<'a, O: MemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, dest: Type<'a>) {
    let parts = memref::CastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), dest };
    rw.replace_with(op, memref::CastOp::default(), memref::CastOp::state(parts, Vec::new(), None));
}

/// The operands of `op` defined by a foldable `memref.cast` replaced by the cast's source, but
/// `except` (upstream `memref::foldMemRefCast`); whether any was
pub(super) fn fold_memref_cast<'a, O: MemrefRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId, except: Option<ValueId>) -> bool {
    let mut changed = false;
    for i in 0..ssa.operands(op).len() {
        let v = ssa.operand(op, i);
        if Some(v) == except {
            continue;
        }
        let Some(c) = def_of::<O, memref::CastOp<'a>>(ssa, v) else { continue };
        let src = ssa.operand(c, 0);
        if memref_cast_foldable(ssa.value_type(src), ssa.value_type(v)) {
            ssa.set_operand(op, i, src);
            changed = true;
        }
    }
    changed
}

/// Which dims of its source `memref.subview` `op` drops
pub(super) fn subview_dropped_dims<'a, O: MemrefRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<bool> {
    let Some(res) = dims_of(ssa, ssa.result(op, 0)) else { return Vec::new() };
    let Some([_, sizes, _]) = slice_lists(ssa, op) else { return Vec::new() };
    let orig: Vec<i64> = sizes.iter().map(|s| ofr_int(ssa, *s).unwrap_or(Dim::DYNAMIC)).collect();
    let mut dropped = alloc::vec![false; orig.len()];
    let mut j = 0;
    for (i, o) in orig.iter().enumerate() {
        if j < res.len() && *o == res[j] {
            j += 1;
            continue;
        }
        dropped[i] = true;
    }
    dropped
}

fn in_place<'a>(changed: bool) -> FoldResult<'a> {
    if changed { FoldResult::InPlace } else { FoldResult::Failed }
}

/// The memref ops with a folder
#[derive(Clone, Copy)]
pub(super) enum MemrefFold {
    AssumeAlignment,
    Load,
    Cast,
    Dealloc,
    Prefetch,
    Store,
    AtomicRmw,
    Copy,
    Dim,
    Rank,
    MemorySpaceCast,
    ReinterpretCast,
    ExpandShape,
    CollapseShape,
    Subview,
    View,
    ExtractStridedMetadata,
    Transpose,
}

pub(super) struct Folder<'b, 'a, O> {
    pub(super) b: &'b mut SSA<'a, O>,
    pub(super) op: OpId,
}

impl<'a, O: MemrefRegistry<'a>> Folder<'_, 'a, O> {
    pub(super) fn fold(&mut self, kind: MemrefFold) -> FoldResult<'a> {
        let (b, op) = (&mut *self.b, self.op);
        match kind {
            MemrefFold::AssumeAlignment => {
                let src = b.operand(op, 0);
                match def_of::<O, memref::AssumeAlignmentOp<'a>>(b, src) {
                    Some(p) if prop(b, p, "alignment") == prop(b, op, "alignment") => Folded::Value(src).into(),
                    _ => FoldResult::Failed,
                }
            }
            MemrefFold::Load => match fold_memref_cast(b, op, None) {
                true => FoldResult::InPlace,
                false => fold_load_of_global(b, op),
            },
            MemrefFold::Cast | MemrefFold::Dealloc | MemrefFold::Prefetch | MemrefFold::Copy => in_place(fold_memref_cast(b, op, None)),
            MemrefFold::Store | MemrefFold::AtomicRmw => {
                let v = b.operand(op, 0);
                in_place(fold_memref_cast(b, op, Some(v)))
            }
            MemrefFold::Dim => fold_dim(b, op),
            MemrefFold::Rank => match b.value_type(b.operand(op, 0)).shape() {
                Some(s) => Folded::Attr(Attribute::index(s.len() as i64)).into(),
                None => FoldResult::Failed,
            },
            MemrefFold::MemorySpaceCast => match def_of::<O, memref::MemorySpaceCastOp<'a>>(b, b.operand(op, 0)) {
                Some(p) => {
                    let s = b.operand(p, 0);
                    b.set_operand(op, 0, s);
                    FoldResult::InPlace
                }
                None => FoldResult::Failed,
            },
            MemrefFold::ReinterpretCast => fold_reinterpret_cast(b, op),
            MemrefFold::ExpandShape => fold_reshape::<O, MemrefShapes>(b, op, true, None),
            MemrefFold::CollapseShape => fold_reshape::<O, MemrefShapes>(b, op, false, None),
            MemrefFold::Subview => fold_subview(b, op),
            MemrefFold::View => {
                let (src, res) = (b.operand(op, 0), b.result(op, 0));
                let static_shape = dims_of(b, res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
                if b.value_type(src) == b.value_type(res) && static_shape && ofr_int(b, Ofr::V(b.operand(op, 1))) == Some(0) {
                    return Folded::Value(src).into();
                }
                FoldResult::Failed
            }
            MemrefFold::ExtractStridedMetadata => fold_extract_strided_metadata(b, op),
            MemrefFold::Transpose => fold_transpose(b, op),
        }
    }
}

fn fold_transpose<'a, O: MemrefRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let (src, res) = (b.operand(op, 0), b.result(op, 0));
    let map = |b: &SSA<'a, O>, o: OpId| b.get::<memref::TransposeOp<'a>>(o).and_then(|t| AffineMap::try_from(&t.permutation).ok());
    let Some(perm) = map(b, op) else { return FoldResult::Failed };
    if perm.is_identity() && b.value_type(src) == b.value_type(res) {
        return Folded::Value(src).into();
    }
    let Some(inner) = def_of::<O, memref::TransposeOp<'a>>(b, src) else { return FoldResult::Failed };
    let Some(other) = map(b, inner) else { return FoldResult::Failed };
    let composed = perm.compose(&other);
    let input = b.operand(inner, 0);
    b.set_operand(op, 0, input);
    if let Some(t) = b.get_mut::<memref::TransposeOp<'a>>(op) {
        t.permutation = Attribute::from(&composed);
    }
    FoldResult::InPlace
}

fn fold_dim<'a, O: MemrefRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let Some(index) = ofr_int(b, Ofr::V(b.operand(op, 1))) else { return FoldResult::Failed };
    let src = b.operand(op, 0);
    let Some(dims) = dims_of(b, src).filter(|_| is_ranked_memref(b.value_type(src))) else { return FoldResult::Failed };
    if index < 0 || index as usize >= dims.len() {
        return FoldResult::Failed;
    }
    let i = index as usize;
    if dims[i] != Dim::DYNAMIC {
        return Folded::Attr(Attribute::index(dims[i])).into();
    }
    let dyn_index = dims[..i].iter().filter(|d| **d == Dim::DYNAMIC).count();
    if let Def::Result(d, _) = b.def(src) {
        if b.is::<memref::AllocOp<'a>>(d) || b.is::<memref::AllocaOp<'a>>(d) {
            return Folded::Value(b.operand(d, dyn_index)).into();
        }
        if b.is::<memref::ViewOp<'a>>(d) {
            return Folded::Value(b.operand(d, 2 + dyn_index)).into();
        }
        if b.is::<memref::SubViewOp<'a>>(d) {
            let dropped = subview_dropped_dims(b, d);
            let mut ri = 0;
            let mut si = 0;
            for (k, dr) in dropped.iter().enumerate() {
                if *dr {
                    continue;
                }
                if ri == i {
                    si = k;
                    break;
                }
                ri += 1;
            }
            if let Some([_, sizes, _]) = slice_lists(b, d)
                && let Ofr::V(v) = sizes[si]
            {
                return Folded::Value(v).into();
            }
            return FoldResult::Failed;
        }
    }
    in_place(fold_memref_cast(b, op, None))
}

fn fold_reinterpret_cast<'a, O: MemrefRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let src = b.operand(op, 0);
    let prev = if let Some(p) = def_of::<O, memref::ReinterpretCastOp<'a>>(b, src) {
        Some(b.operand(p, 0))
    } else if let Some(p) = def_of::<O, memref::CastOp<'a>>(b, src) {
        Some(b.operand(p, 0))
    } else if let Some(p) = def_of::<O, memref::SubViewOp<'a>>(b, src) {
        slice_lists(b, p).is_some_and(|[o, _, _]| o.iter().all(|x| ofr_int(b, *x) == Some(0))).then(|| b.operand(p, 0))
    } else {
        None
    };
    if let Some(p) = prev {
        b.set_operand(op, 0, p);
        return FoldResult::InPlace;
    }
    let res = b.result(op, 0);
    let static_shape = dims_of(b, res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    let offset0 = b.get::<memref::ReinterpretCastOp<'a>>(op).and_then(|r| r.static_offsets.dense_values()).and_then(|o| o.first().copied()) == Some(0);
    if static_shape && b.value_type(src) == b.value_type(res) && offset0 {
        return Folded::Value(src).into();
    }
    FoldResult::Failed
}

fn fold_subview<'a, O: MemrefRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    use crate::analysis::MemrefLayout;
    let (src, res) = (b.operand(op, 0), b.result(op, 0));
    let static_layout = |t: &Type<'_>| match t {
        Type::Shaped(s) => s.strides_and_offset().is_some_and(|(st, o)| !st.contains(&Dim::DYNAMIC) && o != Dim::DYNAMIC) || !s.extras.iter().any(|a| matches!(a, Attribute::Builtin { name, .. } if name == "strided")),
        _ => false,
    };
    let static_shape = dims_of(b, res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    if b.value_type(src) == b.value_type(res) && static_shape && static_layout(b.value_type(res)) {
        return Folded::Value(src).into();
    }
    if let Some(p) = def_of::<O, memref::SubViewOp<'a>>(b, src)
        && let (Some([offs, sizes, strides]), Some([_, psizes, _])) = (slice_lists(b, op), slice_lists(b, p))
    {
        let zero = offs.iter().all(|o| ofr_int(b, *o) == Some(0));
        let one = strides.iter().all(|o| ofr_int(b, *o) == Some(1));
        if zero && one && sizes == psizes && b.value_type(src) == b.value_type(res) {
            return Folded::Value(src).into();
        }
    }
    FoldResult::Failed
}

fn fold_extract_strided_metadata<'a, O: MemrefRegistry<'a>>(b: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    use crate::analysis::MemrefLayout;
    let src = b.operand(op, 0);
    let Type::Shaped(s) = b.value_type(src).clone() else { return FoldResult::Failed };
    let Some((strides, offset)) = s.strides_and_offset() else { return FoldResult::Failed };
    let dims = dims_of(b, src).unwrap_or_default();
    let rank = dims.len();
    let results = b.results(op).to_vec();
    let mut known: Vec<(ValueId, i64)> = Vec::new();
    let mut constify = |v: ValueId, st: i64| {
        if st != Dim::DYNAMIC {
            known.push((v, st));
        }
    };
    constify(results[1], offset);
    for i in 0..rank {
        constify(results[2 + i], dims[i]);
    }
    for i in 0..rank {
        constify(results[2 + rank + i], strides[i]);
    }
    let mut changed = false;
    for (v, c) in known {
        if !b.has_uses(v) {
            continue;
        }
        let k = b.create(arith::Constant { value: Attribute::index(c) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None));
        b.insert(k, At::Before(op));
        let kv = b.result(k, 0);
        b.replace_all_uses(v, kv);
        changed = true;
    }
    if let Some(c) = def_of::<O, memref::CastOp<'a>>(b, src)
        && is_ranked_memref(b.value_type(b.operand(c, 0)))
    {
        let s = b.operand(c, 0);
        b.set_operand(op, 0, s);
        changed = true;
    }
    in_place(changed)
}

/// The constant value of the constant `memref.global` that `memref.get_global` `v` reads, when
/// it is all of one element
fn fold_load_of_global<'a, O: MemrefRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    match constant_global(b, b.operand(op, 0)) {
        Some(c) if c.is_splat() => Folded::Attr(Const::scalar(c.values[0], c.ty.element_type().clone()).into()).into(),
        _ => FoldResult::Failed,
    }
}

/// The initial value of the constant `memref.global` read by the `memref.get_global` defining `v`
pub(super) fn constant_global<'a, O: MemrefRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<Const<'a>> {
    let get = def_of::<O, memref::GetGlobalOp<'a>>(b, v)?;
    let Attribute::SymbolRef(path) = &b.get::<memref::GetGlobalOp<'a>>(get)?.name else { return None };
    let [name] = &path[..] else { return None };
    let mut table = b.parent_op(get)?;
    while !b.spec(table).traits.set.symbol_table {
        table = b.parent_op(table)?;
    }
    let global = b.regions(table).iter().flat_map(|r| b.blocks(*r)).flat_map(|k| b.block_ops(*k)).find_map(|o| {
        let g = b.get::<memref::GlobalOp<'a>>(o)?;
        matches!(&g.sym_name, Attribute::Str { lit, .. } if lit.as_ref() == name.as_ref()).then_some(g)
    })?;
    if !global.constant {
        return None;
    }
    Const::try_from(global.initial_value.as_ref()?).ok().filter(|c| c.elements)
}

/// The lists of `memref.reinterpret_cast` `op` with what its result type knows made constants
pub(super) fn reinterpret_lists<'a, O: MemrefRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<[Vec<Ofr>; 3]> {
    let [mut o, mut s, mut t] = slice_lists(b, op)?;
    let (sizes, strides, offset) = ofr_statics(b.value_type(b.result(op, 0)))?;
    let (o0, s0) = (o.clone(), s.clone());
    ofr_constify(b, &mut o, &[offset]);
    ofr_constify(b, &mut s, &sizes);
    ofr_constify(b, &mut t, &strides);
    for (now, was) in o.iter_mut().zip(o0).chain(s.iter_mut().zip(s0)) {
        if matches!(now, Ofr::C(c) if *c < 0) {
            *now = was;
        }
    }
    Some([o, s, t])
}

/// An alloc (`memref.alloc` / `memref.alloca`) made anew with constant dynamic sizes in its type
/// (upstream `SimplifyAllocConst`), cast back to the old type
pub(super) fn simplify_alloc_const<'a, O: MemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let alloca = b.is::<memref::AllocaOp<'a>>(op);
    let (sizes, symbols, alignment) = if alloca {
        let Some(a) = b.get::<memref::AllocaOp<'a>>(op) else { return false };
        (memref::AllocaOp::dynamic_sizes(b, op).to_vec(), memref::AllocaOp::symbol_operands(b, op).to_vec(), a.alignment.clone())
    } else {
        let Some(a) = b.get::<memref::AllocOp<'a>>(op) else { return false };
        (memref::AllocOp::dynamic_sizes(b, op).to_vec(), memref::AllocOp::symbol_operands(b, op).to_vec(), a.alignment.clone())
    };
    let constant = |v: &ValueId| ofr_int(b, Ofr::V(*v)).filter(|c| *c >= 0);
    if !sizes.iter().any(|v| constant(v).is_some()) {
        return false;
    }
    let rt = result_ty(b, op);
    let Type::Shaped(s) = &rt else { return false };
    let mut dynamic = Vec::new();
    let mut next = sizes.iter();
    let shape: Option<Vec<Dim>> = s.shape.as_ref().map(|dims| {
        dims.iter()
            .map(|d| match d {
                Dim::Dynamic => {
                    let v = next.next().expect("a size per dynamic dim");
                    match constant(v) {
                        Some(c) => Dim::Static(c),
                        None => {
                            dynamic.push(*v);
                            Dim::Dynamic
                        }
                    }
                }
                d => d.clone(),
            })
            .collect()
    });
    let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape, ..*s.clone() }));
    rw.set_before(op);
    let new = if alloca {
        let parts = memref::AllocaOpParts { dynamic_sizes: dynamic, symbol_operands: symbols, dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty };
        rw.put(memref::AllocaOp { alignment }, memref::AllocaOp::state(parts, Vec::new(), None))
    } else {
        let parts = memref::AllocOpParts { dynamic_sizes: dynamic, symbol_operands: symbols, dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty };
        rw.put(memref::AllocOp { alignment }, memref::AllocOp::state(parts, Vec::new(), None))
    };
    replace_by_cast(rw, op, new, rt);
    true
}

/// An alloc only stored into and deallocated goes, with its stores and deallocs (upstream
/// `SimplifyDeadAlloc`)
pub(super) fn simplify_dead_alloc<'a, O: MemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let v = b.result(op, 0);
    let uses = b.uses(v).to_vec();
    let dead = uses.iter().all(|u| if b.is::<memref::StoreOp<'a>>(u.op) { u.index != 0 } else { b.is::<memref::DeallocOp<'a>>(u.op) });
    if !dead {
        return false;
    }
    let mut seen = Vec::new();
    for u in uses {
        if !seen.contains(&u.op) {
            seen.push(u.op);
            rw.erase_op(u.op);
        }
    }
    rw.erase_op(op);
    true
}
