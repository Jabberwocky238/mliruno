//! `gpu-decompose-memrefs` (upstream `GpuDecomposeMemrefsPass`, GPU/Transforms/DecomposeMemrefs.cpp):
//! the loads, stores and subviews of ranked memrefs in a `gpu.launch` made of the memref's base,
//! an offset computed from its strides, and a `memref.reinterpret_cast`

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Contains, Def, Dim, OpId, Shaped, ShapedKind, StridedLayout, Type, ValueId, SSA};
use mlirformat::{affine, gpu, memref, Ofr};
use moremath::Executor;

use crate::analysis::MemrefLayout;
use crate::dialects::_slice::{const_index, ofr_dropped, reinterpret_cast, SliceRegistry, slice_lists};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub(crate) trait DecomposeRegistry<'a>: SliceRegistry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<affine::Apply<'a>> {}

impl<'a, O> DecomposeRegistry<'a> for O where O: SliceRegistry<'a> + Contains<gpu::LaunchOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<affine::Apply<'a>> {}

fn ranked_memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(s),
        _ => None,
    }
}

/// Whether `op` is in a `gpu.launch` (`isInsideLaunch`)
fn in_launch<'a, O: DecomposeRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    core::iter::successors(ssa.parent_op(op), |p| ssa.parent_op(*p)).any(|p| ssa.is::<gpu::LaunchOp<'a>>(p))
}

/// A memref of rank above 0 (`needFlatten`) of an identity or strided layout (`checkLayout`)
fn flattenable<'a, O: DecomposeRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> bool {
    let Some(s) = ranked_memref(ssa.value_type(v)) else { return false };
    let rank = s.shape.as_ref().map_or(0, Vec::len);
    rank != 0 && (s.identity_layout() || matches!(s.layout(), Some(Attribute::Builtin { name, .. }) if name == "strided"))
}

/// `v` as a constant where an `arith.constant` makes it
fn constant_ofr<'a, O: DecomposeRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Ofr {
    const_index(ssa, v).map_or(Ofr::V(v), Ofr::C)
}

/// `expr` of the symbols `values` (upstream `makeComposedFoldedAffineApply`, without composing
/// with the `affine.apply`s that make the values): a constant where every symbol is one, else an
/// `affine.apply` of the values that are not, at the insertion point
fn apply_expr<'a, O: DecomposeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, expr: AffineExpr, values: &[Ofr]) -> Ofr {
    let mut operands = Vec::new();
    let syms: Vec<AffineExpr> = values
        .iter()
        .map(|o| match o {
            Ofr::C(c) => AffineExpr::Const(*c),
            Ofr::V(v) => {
                operands.push(*v);
                AffineExpr::Sym(operands.len() as u32 - 1)
            }
        })
        .collect();
    let e = expr.replace(&[], &syms).simplify(0, operands.len() as u32);
    if let AffineExpr::Const(c) = e {
        return Ofr::C(c);
    }
    let map = Attribute::from(&AffineMap { dims: 0, syms: operands.len() as u32, results: vec![e] });
    let parts = affine::ApplyParts { map_operands: operands, operands_ty: Type::Index, result: Type::Index };
    Ofr::V(rw.put(affine::Apply { map }, affine::Apply::state(parts, Vec::new(), None)))
}

/// A `memref.extract_strided_metadata` of `src` just after `src` is made: its base, offset,
/// sizes and strides
fn extract_metadata<'a, O: DecomposeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId) -> Option<Vec<ValueId>> {
    let ssa = rw.ssa();
    let s = ranked_memref(ssa.value_type(src))?.clone();
    let rank = s.shape.as_ref()?.len();
    match ssa.def(src) {
        Def::Result(d, _) => rw.set_after(d),
        Def::Arg(blk, _) => rw.set_start(blk),
        _ => return None,
    }
    let base = Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras: s.extras.iter().filter(|a| !a.is_layout()).cloned().collect() }));
    let parts = memref::ExtractStridedMetadataOpParts { source: src, source_ty: Type::Shaped(Box::new(s)), base_buffer: base, offset: Type::Index, sizes: vec![Type::Index; rank], strides: vec![Type::Index; rank] };
    let ex = rw.create(memref::ExtractStridedMetadataOp::default(), memref::ExtractStridedMetadataOp::state(parts, Vec::new(), None));
    rw.set_before(op);
    Some(rw.ssa().results(ex).to_vec())
}

/// `getFlatOffsetAndStrides`: `src`'s base, the offset of `offsets` in it, and, of `strides`
/// given, the strides they are
fn flat<'a, O: DecomposeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, offsets: &[Ofr], strides: Option<&[Ofr]>) -> Option<(ValueId, Ofr, Vec<Ofr>)> {
    let s = ranked_memref(rw.ssa().value_type(src))?.clone();
    let rank = s.shape.as_ref()?.len();
    let (src_strides, src_offset) = s.strides_and_offset()?;
    let er = extract_metadata(rw, op, src)?;
    let dim = |rw: &Rewriter<'_, 'a, O>, d: i64, v: ValueId| if d == Dim::DYNAMIC { constant_ofr(rw.ssa(), v) } else { Ofr::C(d) };
    let mut values = vec![Ofr::C(0); 2 * rank + 1];
    values[0] = dim(rw, src_offset, er[1]);
    let mut expr = AffineExpr::Sym(0);
    let mut out = Vec::new();
    for i in 0..rank {
        let orig = dim(rw, src_strides[i], er[2 + rank + i]);
        if let Some(sub) = strides {
            out.push(apply_expr(rw, AffineExpr::Sym(0).mul(AffineExpr::Sym(1)), &[sub[i], orig]));
        }
        let (o, st) = (1 + 2 * i, 2 + 2 * i);
        expr = expr.add(AffineExpr::Sym(o as u32).mul(AffineExpr::Sym(st as u32)));
        values[o] = offsets[i];
        values[st] = orig;
    }
    let offset = apply_expr(rw, expr, &values);
    Some((er[0], offset, out))
}

/// `inferCastResultType`: of `base`'s element and memory space, rank 0, at `offset`
fn cast_type<'a>(base: &Type<'a>, offset: &Ofr) -> Option<Type<'a>> {
    let s = ranked_memref(base)?;
    let offset = match offset {
        Ofr::C(c) => *c,
        Ofr::V(_) => Dim::DYNAMIC,
    };
    let mut extras: Vec<Attribute<'a>> = vec![StridedLayout { strides: Vec::new(), offset }.into()];
    extras.extend(s.extras.iter().filter(|a| !a.is_layout()).cloned());
    Some(Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras })))
}

/// `getFlatMemref`: `src` at `indices` as a memref of rank 0
fn flat_memref<'a, O: DecomposeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, indices: &[ValueId]) -> Option<ValueId> {
    let offsets: Vec<Ofr> = indices.iter().map(|v| constant_ofr(rw.ssa(), *v)).collect();
    let (base, offset, _) = flat(rw, op, src, &offsets, None)?;
    let ty = cast_type(rw.ssa().value_type(base), &offset)?;
    Some(reinterpret_cast(rw, base, &[vec![offset], Vec::new(), Vec::new()], ty))
}

/// `FlattenLoad`
pub struct FlattenLoad;

impl<'a, O: DecomposeRegistry<'a>> Pattern<'a, O> for FlattenLoad {
    const NAME: &'static str = "FlattenLoad";

    fn matches(op: &O) -> bool {
        Contains::<memref::LoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let l = memref::LoadOp::parts(b, op);
        if !in_launch(b, op) || !flattenable(b, l.memref) {
            return false;
        }
        let Some(old) = b.get::<memref::LoadOp<'a>>(op).cloned() else { return false };
        let Some(flat) = flat_memref(rw, op, l.memref, &l.indices) else { return false };
        let memref_ty = rw.ssa().value_type(flat).clone();
        let parts = memref::LoadOpParts { memref: flat, indices: Vec::new(), memref_ty, indices_ty: Type::Index, result: l.result };
        rw.replace_with(op, old, memref::LoadOp::state(parts, Vec::new(), None));
        true
    }
}

/// `FlattenStore`
pub struct FlattenStore;

impl<'a, O: DecomposeRegistry<'a>> Pattern<'a, O> for FlattenStore {
    const NAME: &'static str = "FlattenStore";

    fn matches(op: &O) -> bool {
        Contains::<memref::StoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let s = memref::StoreOp::parts(b, op);
        if !in_launch(b, op) || !flattenable(b, s.memref) {
            return false;
        }
        let Some(old) = b.get::<memref::StoreOp<'a>>(op).cloned() else { return false };
        let Some(flat) = flat_memref(rw, op, s.memref, &s.indices) else { return false };
        let memref_ty = rw.ssa().value_type(flat).clone();
        let parts = memref::StoreOpParts { value: s.value, memref: flat, indices: Vec::new(), value_ty: s.value_ty, memref_ty, indices_ty: Type::Index };
        rw.replace_with(op, old, memref::StoreOp::state(parts, Vec::new(), None));
        true
    }
}

/// `FlattenSubview`
pub struct FlattenSubview;

impl<'a, O: DecomposeRegistry<'a>> Pattern<'a, O> for FlattenSubview {
    const NAME: &'static str = "FlattenSubview";

    fn matches(op: &O) -> bool {
        Contains::<memref::SubViewOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let source = b.operand(op, 0);
        if !in_launch(b, op) || !flattenable(b, source) {
            return false;
        }
        let Some([offsets, sizes, strides]) = slice_lists(b, op) else { return false };
        let ty = b.value_type(b.result(op, 0)).clone();
        let reduced: Vec<i64> = ty.dims().unwrap_or_default();
        let dropped = ofr_dropped(&sizes, &reduced);
        let Some((base, offset, strides)) = flat(rw, op, source, &offsets, Some(&strides)) else { return false };
        let (mut fs, mut ft) = (Vec::new(), Vec::new());
        for i in 0..sizes.len() {
            if dropped.get(i).copied().unwrap_or(false) {
                continue;
            }
            fs.push(sizes[i]);
            ft.push(strides[i]);
        }
        let v = reinterpret_cast(rw, base, &[vec![offset], fs, ft], ty);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `gpu-decompose-memrefs`: the patterns applied greedily in the op's regions
pub struct GpuDecomposeMemrefs;

impl<'a, O: Rewrites<'a> + DecomposeRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for GpuDecomposeMemrefs {
    const NAME: &'static str = "gpu-decompose-memrefs";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (FlattenLoad, (FlattenStore, (FlattenSubview, ())))> = Selection::all();
        let _ = apply_greedily::<O, _, crate::rewrite::Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
