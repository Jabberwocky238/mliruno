//! What linalg's folds and canonicalization patterns share (upstream `LinalgOps.cpp`): shaped
//! types, the indexing maps and inits of the structured ops whose maps are known here, structured
//! ops made with their one-yield bodies, `linalg.pack` / `linalg.unpack` as a relayout, the folds.
//!
//! Not yet: the indexing maps of the named structured ops (OpDSL) and DestinationStyleOpInterface
//! for every structured op, which mlirformat does not expose yet; the patterns that need them work
//! on the ops whose maps and inits are known here (fill, copy, generic, transpose, broadcast).

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;
use mlircontext::{AffineExpr, AffineMap, At, Attribute, Const, Contains, Def, Dim, Mapping, NamedAttr, OpId, Shaped, ShapedKind, Str, Type, ValueId, SSA};
use mlirformat::{affine, arith, linalg, memref, sparse_tensor, tensor, Ofr};

pub(super) use super::super::_slice::{ofr_int, ofr_mixed, ofr_parts, slice_lists, SliceRegistry};
use crate::analysis::memref_cast_foldable;
use crate::rewrite::{FoldResult, Folded, Operands, Pattern, Rewriter};

/// What linalg's folds and patterns ask of a registry: mlirformat's (properties by name) and the
/// ops they look at or make
pub(super) trait LinalgRegistry<'a>:
    SliceRegistry<'a>
    + Contains<affine::Apply<'a>>
    + Contains<linalg::Broadcast<'a>>
    + Contains<linalg::Copy<'a>>
    + Contains<linalg::Fill<'a>>
    + Contains<linalg::Generic<'a>>
    + Contains<linalg::IndexOp<'a>>
    + Contains<linalg::PackOp<'a>>
    + Contains<linalg::SoftmaxOp<'a>>
    + Contains<linalg::Transpose<'a>>
    + Contains<linalg::UnPackOp<'a>>
    + Contains<linalg::Yield<'a>>
    + Contains<memref::CastOp<'a>>
    + Contains<sparse_tensor::ConvertOp<'a>>
    + Contains<tensor::CastOp<'a>>
    + Contains<tensor::CollapseShapeOp<'a>>
    + Contains<tensor::ConcatOp<'a>>
    + Contains<tensor::EmptyOp<'a>>
    + Contains<tensor::ExtractOp<'a>>
    + Contains<tensor::ExpandShapeOp<'a>>
    + Contains<tensor::PadOp<'a>>
    + Contains<tensor::YieldOp<'a>>
    + Contains<linalg::Abs<'a>>
    + Contains<linalg::Add<'a>>
    + Contains<linalg::BatchMatmul<'a>>
    + Contains<linalg::BatchMatvec<'a>>
    + Contains<linalg::BatchMmt4d<'a>>
    + Contains<linalg::BatchReduceMatmul<'a>>
    + Contains<linalg::BatchVecmat<'a>>
    + Contains<linalg::Ceil<'a>>
    + Contains<linalg::Contract<'a>>
    + Contains<linalg::Conv1dNcwFcw<'a>>
    + Contains<linalg::Conv1dNwcWcf<'a>>
    + Contains<linalg::Conv1d<'a>>
    + Contains<linalg::Conv2dNchwFchw<'a>>
    + Contains<linalg::Conv2dNchwFchwQ<'a>>
    + Contains<linalg::Conv2dNgchwFgchw<'a>>
    + Contains<linalg::Conv2dNgchwGfchw<'a>>
    + Contains<linalg::Conv2dNgchwGfchwQ<'a>>
    + Contains<linalg::Conv2dNhwcFhwc<'a>>
    + Contains<linalg::Conv2dNhwcFhwcQ<'a>>
    + Contains<linalg::Conv2dNhwcHwcf<'a>>
    + Contains<linalg::Conv2dNhwcHwcfQ<'a>>
    + Contains<linalg::Conv2dNhwgcGfhwc<'a>>
    + Contains<linalg::Conv2dNhwgcGfhwcQ<'a>>
    + Contains<linalg::Conv2d<'a>>
    + Contains<linalg::Conv3dNcdhwFcdhw<'a>>
    + Contains<linalg::Conv3dNdhwcDhwcf<'a>>
    + Contains<linalg::Conv3dNdhwcDhwcfQ<'a>>
    + Contains<linalg::Conv3d<'a>>
    + Contains<linalg::DepthwiseConv1dNcwCw<'a>>
    + Contains<linalg::DepthwiseConv1dNwcWc<'a>>
    + Contains<linalg::DepthwiseConv1dNwcWcm<'a>>
    + Contains<linalg::DepthwiseConv2dNchwChw<'a>>
    + Contains<linalg::DepthwiseConv2dNhwcHwc<'a>>
    + Contains<linalg::DepthwiseConv2dNhwcHwcQ<'a>>
    + Contains<linalg::DepthwiseConv2dNhwcHwcm<'a>>
    + Contains<linalg::DepthwiseConv2dNhwcHwcmQ<'a>>
    + Contains<linalg::DepthwiseConv3dNcdhwCdhw<'a>>
    + Contains<linalg::DepthwiseConv3dNdhwcDhwc<'a>>
    + Contains<linalg::DepthwiseConv3dNdhwcDhwcm<'a>>
    + Contains<linalg::Div<'a>>
    + Contains<linalg::DivUnsigned<'a>>
    + Contains<linalg::Dot<'a>>
    + Contains<linalg::Elementwise<'a>>
    + Contains<linalg::Erf<'a>>
    + Contains<linalg::Exp<'a>>
    + Contains<linalg::FillRng2d<'a>>
    + Contains<linalg::Floor<'a>>
    + Contains<linalg::Log<'a>>
    + Contains<linalg::Matmul<'a>>
    + Contains<linalg::Matvec<'a>>
    + Contains<linalg::Max<'a>>
    + Contains<linalg::Min<'a>>
    + Contains<linalg::Mmt4d<'a>>
    + Contains<linalg::Mul<'a>>
    + Contains<linalg::Negf<'a>>
    + Contains<linalg::PoolingNchwMax<'a>>
    + Contains<linalg::PoolingNchwSum<'a>>
    + Contains<linalg::PoolingNcwMax<'a>>
    + Contains<linalg::PoolingNcwSum<'a>>
    + Contains<linalg::PoolingNdhwcMax<'a>>
    + Contains<linalg::PoolingNdhwcMin<'a>>
    + Contains<linalg::PoolingNdhwcSum<'a>>
    + Contains<linalg::PoolingNhwcMax<'a>>
    + Contains<linalg::PoolingNhwcMaxUnsigned<'a>>
    + Contains<linalg::PoolingNhwcMin<'a>>
    + Contains<linalg::PoolingNhwcMinUnsigned<'a>>
    + Contains<linalg::PoolingNhwcSum<'a>>
    + Contains<linalg::PoolingNwcMax<'a>>
    + Contains<linalg::PoolingNwcMaxUnsigned<'a>>
    + Contains<linalg::PoolingNwcMin<'a>>
    + Contains<linalg::PoolingNwcMinUnsigned<'a>>
    + Contains<linalg::PoolingNwcSum<'a>>
    + Contains<linalg::Powf<'a>>
    + Contains<linalg::QuantizedBatchMatmul<'a>>
    + Contains<linalg::QuantizedMatmul<'a>>
    + Contains<linalg::Reciprocal<'a>>
    + Contains<linalg::Round<'a>>
    + Contains<linalg::Rsqrt<'a>>
    + Contains<linalg::Select<'a>>
    + Contains<linalg::Sqrt<'a>>
    + Contains<linalg::Square<'a>>
    + Contains<linalg::Sub<'a>>
    + Contains<linalg::Tanh<'a>>
    + Contains<linalg::Vecmat<'a>>
{
}

impl<'a, O> LinalgRegistry<'a> for O where
    O: SliceRegistry<'a>
        + Contains<affine::Apply<'a>>
        + Contains<linalg::Broadcast<'a>>
        + Contains<linalg::Copy<'a>>
        + Contains<linalg::Fill<'a>>
        + Contains<linalg::Generic<'a>>
        + Contains<linalg::IndexOp<'a>>
        + Contains<linalg::PackOp<'a>>
        + Contains<linalg::SoftmaxOp<'a>>
        + Contains<linalg::Transpose<'a>>
        + Contains<linalg::UnPackOp<'a>>
        + Contains<linalg::Yield<'a>>
        + Contains<memref::CastOp<'a>>
        + Contains<sparse_tensor::ConvertOp<'a>>
        + Contains<tensor::CastOp<'a>>
        + Contains<tensor::CollapseShapeOp<'a>>
        + Contains<tensor::ConcatOp<'a>>
        + Contains<tensor::EmptyOp<'a>>
        + Contains<tensor::ExtractOp<'a>>
        + Contains<tensor::ExpandShapeOp<'a>>
        + Contains<tensor::PadOp<'a>>
        + Contains<tensor::YieldOp<'a>>
        + Contains<linalg::Abs<'a>>
        + Contains<linalg::Add<'a>>
        + Contains<linalg::BatchMatmul<'a>>
        + Contains<linalg::BatchMatvec<'a>>
        + Contains<linalg::BatchMmt4d<'a>>
        + Contains<linalg::BatchReduceMatmul<'a>>
        + Contains<linalg::BatchVecmat<'a>>
        + Contains<linalg::Ceil<'a>>
        + Contains<linalg::Contract<'a>>
        + Contains<linalg::Conv1dNcwFcw<'a>>
        + Contains<linalg::Conv1dNwcWcf<'a>>
        + Contains<linalg::Conv1d<'a>>
        + Contains<linalg::Conv2dNchwFchw<'a>>
        + Contains<linalg::Conv2dNchwFchwQ<'a>>
        + Contains<linalg::Conv2dNgchwFgchw<'a>>
        + Contains<linalg::Conv2dNgchwGfchw<'a>>
        + Contains<linalg::Conv2dNgchwGfchwQ<'a>>
        + Contains<linalg::Conv2dNhwcFhwc<'a>>
        + Contains<linalg::Conv2dNhwcFhwcQ<'a>>
        + Contains<linalg::Conv2dNhwcHwcf<'a>>
        + Contains<linalg::Conv2dNhwcHwcfQ<'a>>
        + Contains<linalg::Conv2dNhwgcGfhwc<'a>>
        + Contains<linalg::Conv2dNhwgcGfhwcQ<'a>>
        + Contains<linalg::Conv2d<'a>>
        + Contains<linalg::Conv3dNcdhwFcdhw<'a>>
        + Contains<linalg::Conv3dNdhwcDhwcf<'a>>
        + Contains<linalg::Conv3dNdhwcDhwcfQ<'a>>
        + Contains<linalg::Conv3d<'a>>
        + Contains<linalg::DepthwiseConv1dNcwCw<'a>>
        + Contains<linalg::DepthwiseConv1dNwcWc<'a>>
        + Contains<linalg::DepthwiseConv1dNwcWcm<'a>>
        + Contains<linalg::DepthwiseConv2dNchwChw<'a>>
        + Contains<linalg::DepthwiseConv2dNhwcHwc<'a>>
        + Contains<linalg::DepthwiseConv2dNhwcHwcQ<'a>>
        + Contains<linalg::DepthwiseConv2dNhwcHwcm<'a>>
        + Contains<linalg::DepthwiseConv2dNhwcHwcmQ<'a>>
        + Contains<linalg::DepthwiseConv3dNcdhwCdhw<'a>>
        + Contains<linalg::DepthwiseConv3dNdhwcDhwc<'a>>
        + Contains<linalg::DepthwiseConv3dNdhwcDhwcm<'a>>
        + Contains<linalg::Div<'a>>
        + Contains<linalg::DivUnsigned<'a>>
        + Contains<linalg::Dot<'a>>
        + Contains<linalg::Elementwise<'a>>
        + Contains<linalg::Erf<'a>>
        + Contains<linalg::Exp<'a>>
        + Contains<linalg::FillRng2d<'a>>
        + Contains<linalg::Floor<'a>>
        + Contains<linalg::Log<'a>>
        + Contains<linalg::Matmul<'a>>
        + Contains<linalg::Matvec<'a>>
        + Contains<linalg::Max<'a>>
        + Contains<linalg::Min<'a>>
        + Contains<linalg::Mmt4d<'a>>
        + Contains<linalg::Mul<'a>>
        + Contains<linalg::Negf<'a>>
        + Contains<linalg::PoolingNchwMax<'a>>
        + Contains<linalg::PoolingNchwSum<'a>>
        + Contains<linalg::PoolingNcwMax<'a>>
        + Contains<linalg::PoolingNcwSum<'a>>
        + Contains<linalg::PoolingNdhwcMax<'a>>
        + Contains<linalg::PoolingNdhwcMin<'a>>
        + Contains<linalg::PoolingNdhwcSum<'a>>
        + Contains<linalg::PoolingNhwcMax<'a>>
        + Contains<linalg::PoolingNhwcMaxUnsigned<'a>>
        + Contains<linalg::PoolingNhwcMin<'a>>
        + Contains<linalg::PoolingNhwcMinUnsigned<'a>>
        + Contains<linalg::PoolingNhwcSum<'a>>
        + Contains<linalg::PoolingNwcMax<'a>>
        + Contains<linalg::PoolingNwcMaxUnsigned<'a>>
        + Contains<linalg::PoolingNwcMin<'a>>
        + Contains<linalg::PoolingNwcMinUnsigned<'a>>
        + Contains<linalg::PoolingNwcSum<'a>>
        + Contains<linalg::Powf<'a>>
        + Contains<linalg::QuantizedBatchMatmul<'a>>
        + Contains<linalg::QuantizedMatmul<'a>>
        + Contains<linalg::Reciprocal<'a>>
        + Contains<linalg::Round<'a>>
        + Contains<linalg::Rsqrt<'a>>
        + Contains<linalg::Select<'a>>
        + Contains<linalg::Sqrt<'a>>
        + Contains<linalg::Square<'a>>
        + Contains<linalg::Sub<'a>>
        + Contains<linalg::Tanh<'a>>
        + Contains<linalg::Vecmat<'a>>
{
}

pub(super) fn def_of<O: mlircontext::Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

pub(super) fn dense_i64<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Vec<i64> {
    prop(ssa, op, name).as_ref().and_then(Attribute::dense_values).unwrap_or_default()
}

pub(super) fn types<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

pub(super) fn result_ty<'a, O: mlircontext::Registry>(ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
    ssa.value_type(ssa.result(op, 0)).clone()
}

/// The constant value of the `arith.constant` defining `v`
pub(super) fn constant_of<'a, O: LinalgRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    Some(ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?.value.clone())
}

/// Whether `op` is a linalg structured op (`LinalgOp`)
pub(super) fn is_linalg_op<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    ssa.spec(op).traits.set.linalg_op
}

/// Whether casting `source` to `target` keeps every static dim (upstream
/// `tensor::preservesStaticInformation`)
pub(super) fn preserves_static(source: &Type<'_>, target: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(t)) = (source, target) else { return false };
    let (Some(ss), Some(ts)) = (&s.shape, &t.shape) else { return false };
    s.kind == ShapedKind::Tensor && t.kind == s.kind && s.elem == t.elem && s.extras == t.extras && ss.len() == ts.len() && !ss.iter().zip(ts).any(|(a, b)| matches!(a, Dim::Static(_)) && !matches!(b, Dim::Static(_)))
}

/// The `tensor.cast` defining `v` when it can fold into its consumer
pub(super) fn foldable_cast<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
    def_of::<O, tensor::CastOp<'a>>(b, v).filter(|c| preserves_static(b.value_type(b.result(*c, 0)), b.value_type(b.operand(*c, 0))))
}

/// Shaped types
pub(super) struct Lg;

impl Lg {
    pub(super) fn dims(t: &Type<'_>) -> Option<Vec<i64>> {
        t.dims()
    }

    fn kind(t: &Type<'_>) -> Option<ShapedKind> {
        match t {
            Type::Shaped(s) => Some(s.kind),
            _ => None,
        }
    }

    pub(super) fn is_tensor(t: &Type<'_>) -> bool {
        Self::kind(t) == Some(ShapedKind::Tensor)
    }

    pub(super) fn is_memref(t: &Type<'_>) -> bool {
        Self::kind(t) == Some(ShapedKind::MemRef)
    }

    pub(super) fn is_scalar(t: &Type<'_>) -> bool {
        !Self::is_tensor(t) && !Self::is_memref(t)
    }

    pub(super) fn static_shape(t: &Type<'_>) -> bool {
        Self::dims(t).is_some_and(|d| !d.contains(&Dim::DYNAMIC))
    }

    pub(super) fn with_dims<'a>(t: &Type<'a>, dims: &[i64]) -> Type<'a> {
        let Type::Shaped(s) = t else { return t.clone() };
        let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape), ..*s.clone() }))
    }

    pub(super) fn tensor<'a>(dims: &[i64], elem: Type<'a>) -> Type<'a> {
        Self::with_dims(&Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: None, elem: elem.into(), extras: Vec::new() })), dims)
    }

    pub(super) fn results_for<'a>(init: &Type<'a>) -> Vec<Type<'a>> {
        if Self::is_tensor(init) { vec![init.clone()] } else { Vec::new() }
    }

    pub(super) fn int(a: Option<&Attribute<'_>>) -> Option<i64> {
        match a? {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }

    pub(super) fn invert(p: &[i64]) -> Vec<i64> {
        let mut inv = vec![0; p.len()];
        for (i, x) in p.iter().enumerate() {
            inv[*x as usize] = i as i64;
        }
        inv
    }

    pub(super) fn permute<T: Clone>(v: &[T], p: &[i64]) -> Vec<T> {
        p.iter().map(|i| v[*i as usize].clone()).collect()
    }

    pub(super) fn is_identity(p: &[i64]) -> bool {
        p.iter().enumerate().all(|(i, x)| *x == i as i64)
    }

    pub(super) fn drop_dims(perm: &[i64], drop: &[i64]) -> Vec<i64> {
        let mut res = Vec::new();
        for p in perm {
            let mut target = *p;
            let mut dropped = false;
            for d in drop {
                if d == p {
                    dropped = true;
                    break;
                }
                if d < p {
                    target -= 1;
                }
            }
            if !dropped {
                res.push(target);
            }
        }
        res
    }

    pub(super) fn projected_permutation(m: &AffineMap) -> bool {
        if m.syms > 0 || m.results.len() > m.dims as usize {
            return false;
        }
        let mut seen = vec![false; m.dims as usize];
        m.results.iter().all(|e| match e {
            AffineExpr::Dim(d) if !seen[*d as usize] => {
                seen[*d as usize] = true;
                true
            }
            _ => false,
        })
    }

    pub(super) fn cast_compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
        if !Self::is_tensor(a) || !Self::is_tensor(b) || a.element_type() != b.element_type() {
            return false;
        }
        match (Self::dims(a), Self::dims(b)) {
            (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| *p == Dim::DYNAMIC || *q == Dim::DYNAMIC || p == q),
            _ => true,
        }
    }

    pub(super) fn sparse(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.extras.iter().any(|e| format!("{e}").starts_with("#sparse_tensor.encoding")))
    }
}

/// The operand indices of the inits of `op`, for the structured ops whose inits are known here
/// (DestinationStyleOpInterface for the rest waits on mlirformat)
pub(super) fn dps_inits<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<Range<usize>> {
    let ins_outs = |n_in: usize, n_out: usize| Some(n_in..n_in + n_out);
    if b.is::<linalg::Generic<'a>>(op) {
        return ins_outs(linalg::Generic::inputs(b, op).len(), linalg::Generic::outputs(b, op).len());
    }
    if b.is::<linalg::Fill<'a>>(op) {
        return ins_outs(linalg::Fill::inputs(b, op).len(), linalg::Fill::outputs(b, op).len());
    }
    if b.is::<linalg::Copy<'a>>(op) {
        return ins_outs(linalg::Copy::inputs(b, op).len(), linalg::Copy::outputs(b, op).len());
    }
    if b.is::<linalg::Transpose<'a>>(op) || b.is::<linalg::Broadcast<'a>>(op) {
        return Some(1..2);
    }
    None
}

/// The indexing maps of `op`, for the structured ops whose maps are known here (a generic's own,
/// those of fill, copy, transpose and broadcast); the named ops' (OpDSL) wait on mlirformat
pub(super) fn indexing_maps<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<Vec<AffineMap>> {
    if let Some(g) = b.get::<linalg::Generic<'a>>(op) {
        let Attribute::Array(ms) = &g.indexing_maps else { return None };
        return ms.iter().map(|m| AffineMap::try_from(m).ok()).collect();
    }
    let inits = dps_inits(b, op)?;
    let rank = Lg::dims(b.value_type(*b.operands(op).get(inits.start)?))?.len() as u32;
    let id = AffineMap::identity(rank);
    let map = |results: Vec<AffineExpr>| AffineMap { dims: rank, syms: 0, results };
    if b.is::<linalg::Transpose<'a>>(op) {
        let inv = Lg::invert(&dense_i64(b, op, "permutation"));
        return Some(vec![map(inv.iter().map(|i| AffineExpr::Dim(*i as u32)).collect()), id]);
    }
    if b.is::<linalg::Broadcast<'a>>(op) {
        let drop = dense_i64(b, op, "dimensions");
        return Some(vec![map((0..rank).filter(|d| !drop.contains(&i64::from(*d))).map(AffineExpr::Dim).collect()), id]);
    }
    if b.is::<linalg::Fill<'a>>(op) || b.is::<linalg::Copy<'a>>(op) {
        return Some(b.operands(op).iter().map(|v| if Lg::dims(b.value_type(*v)).is_none_or(|d| d.is_empty()) { map(Vec::new()) } else { id.clone() }).collect());
    }
    None
}

/// The static sizes of the loops of `op`, from its operands' shapes through its maps
pub(super) fn static_loop_ranges<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<Vec<i64>> {
    let maps = indexing_maps(b, op)?;
    let mut flat = Vec::new();
    for (v, m) in b.operands(op).iter().zip(&maps) {
        flat.extend(m.results.iter().zip(Lg::dims(b.value_type(*v)).unwrap_or_default()));
    }
    (0..maps.first()?.dims).map(|d| flat.iter().find(|(e, _)| **e == AffineExpr::Dim(d)).map(|(_, s)| *s)).collect()
}

pub(super) fn pure_tensor<O: mlircontext::Registry>(b: &SSA<'_, O>, op: OpId) -> bool {
    b.operands(op).iter().all(|v| !Lg::is_memref(b.value_type(*v)))
}

pub(super) fn pure_buffer<O: mlircontext::Registry>(b: &SSA<'_, O>, op: OpId) -> bool {
    b.operands(op).iter().all(|v| !Lg::is_tensor(b.value_type(*v)))
}

fn same_int_or_value<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, x: Ofr, y: Ofr) -> bool {
    x == y || matches!((ofr_int(b, x), ofr_int(b, y)), (Some(p), Some(q)) if p == q)
}

pub(super) fn same_fold_result<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, x: ValueId, y: ValueId) -> bool {
    match (constant_of(b, x), constant_of(b, y)) {
        (Some(p), Some(q)) => p == q,
        (None, None) => x == y,
        _ => false,
    }
}

/// The value `tensor.pad` `pad` pads with, when it is the same everywhere: a constant, or a value
/// from outside its region
pub(super) fn constant_padding<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, pad: OpId) -> Option<ValueId> {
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

/// The mixed low and high padding of `tensor.pad` `op`, constant operands folded in
pub(super) fn pad_lists<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> [Vec<Ofr>; 2] {
    let Some(p) = b.get::<tensor::PadOp<'a>>(op) else { return Default::default() };
    let fold = |o: Ofr| ofr_int(b, o).map_or(o, Ofr::C);
    let list = |st: &Attribute<'_>, dy: &[ValueId]| ofr_mixed(&st.dense_values().unwrap_or_default(), dy).into_iter().map(fold).collect();
    [list(&p.static_low, tensor::PadOp::low(b, op)), list(&p.static_high, tensor::PadOp::high(b, op))]
}

/// The type of a `tensor.concat` of `inputs` along `dim`
pub(super) fn concat_type<'a, O: LinalgRegistry<'a>>(b: &SSA<'a, O>, inputs: &[ValueId], dim: usize) -> Option<Type<'a>> {
    let tys: Vec<Vec<i64>> = inputs.iter().map(|v| b.value_type(*v).dims()).collect::<Option<_>>()?;
    let rank = tys.first()?.len();
    let mut sizes = vec![Dim::DYNAMIC; rank];
    for (i, s) in sizes.iter_mut().enumerate() {
        if i == dim {
            *s = tys.iter().try_fold(0i64, |acc, t| (t[i] != Dim::DYNAMIC).then(|| acc + t[i])).unwrap_or(Dim::DYNAMIC);
            continue;
        }
        for t in &tys {
            if *s == Dim::DYNAMIC {
                *s = t[i];
            }
        }
    }
    Some(Lg::tensor(&sizes, b.value_type(inputs[0]).element_type().clone()))
}

/// `map` applied to `operands`: a constant when every operand is (or the map makes it one),
/// else an `affine.apply` of the values at the insertion point (upstream
/// `makeComposedFoldedAffineApply`, not composed with producing applies yet)
pub(super) fn folded_apply<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, map: &AffineMap, operands: &[Ofr]) -> Ofr {
    let mut values = Vec::new();
    let (mut nd, mut ns) = (0, 0);
    let mut sub = |o: &Ofr, sym: bool| match ofr_int(rw.ssa(), *o) {
        Some(c) => AffineExpr::Const(c),
        None => {
            let Ofr::V(v) = o else { unreachable!("a non-constant is a value") };
            values.push(*v);
            if sym {
                ns += 1;
                AffineExpr::Sym(ns - 1)
            } else {
                nd += 1;
                AffineExpr::Dim(nd - 1)
            }
        }
    };
    let dims: Vec<AffineExpr> = operands[..map.dims as usize].iter().map(|o| sub(o, false)).collect();
    let syms: Vec<AffineExpr> = operands[map.dims as usize..].iter().map(|o| sub(o, true)).collect();
    let m = map.replace(&dims, &syms, nd, ns).simplified();
    if let [e] = &m.results[..]
        && let Some(c) = e.as_const()
    {
        return Ofr::C(c);
    }
    let parts = affine::ApplyParts { map_operands: values, operands_ty: Type::Index, result: Type::Index };
    Ofr::V(rw.put(affine::Apply { map: Attribute::from(&m) }, affine::Apply::state(parts, Vec::new(), None)))
}

/// A `linalg.pack` or `linalg.unpack`: what both carry
pub(super) struct Relayout<'a> {
    pub(super) pack: bool,
    pub(super) source: ValueId,
    pub(super) dest: ValueId,
    pub(super) padding: Option<ValueId>,
    pub(super) tiles: Vec<Ofr>,
    pub(super) inner: Vec<i64>,
    pub(super) outer: Vec<i64>,
    pub(super) attrs: Vec<NamedAttr<'a>>,
}

impl<'a> Relayout<'a> {
    /// The relayout `op` is: a `linalg.pack` or `linalg.unpack`
    pub(super) fn of<O: LinalgRegistry<'a>>(b: &SSA<'a, O>, op: OpId) -> Option<Self> {
        let attrs = b.attrs(op).to_vec();
        let statics = |a: &Attribute<'_>| a.dense_values().unwrap_or_default();
        let outer = |o: &Option<Attribute<'_>>| o.as_ref().map(statics).unwrap_or_default();
        if let Some(p) = b.get::<linalg::PackOp<'a>>(op) {
            let tiles = ofr_mixed(&statics(&p.static_inner_tiles), linalg::PackOp::inner_tiles(b, op));
            let padding = linalg::PackOp::padding_value(b, op).first().copied();
            return Some(Self { pack: true, source: b.operand(op, 0), dest: b.operand(op, 1), padding, tiles, inner: statics(&p.inner_dims_pos), outer: outer(&p.outer_dims_perm), attrs });
        }
        let u = b.get::<linalg::UnPackOp<'a>>(op)?;
        let tiles = ofr_mixed(&statics(&u.static_inner_tiles), linalg::UnPackOp::inner_tiles(b, op));
        Some(Self { pack: false, source: b.operand(op, 0), dest: b.operand(op, 1), padding: None, tiles, inner: statics(&u.inner_dims_pos), outer: outer(&u.outer_dims_perm), attrs })
    }

    /// The relayout made anew at the insertion point
    pub(super) fn create<O: LinalgRegistry<'a>>(&self, rw: &mut Rewriter<'_, 'a, O>) -> ValueId {
        let (inner_tiles, static_inner_tiles) = ofr_parts(&self.tiles);
        let outer_dims_perm = (!self.outer.is_empty()).then(|| Attribute::dense_i64(&self.outer));
        let inner_dims_pos = Attribute::dense_i64(&self.inner);
        let b = rw.ssa();
        let (source_ty, dest_ty) = (b.value_type(self.source).clone(), b.value_type(self.dest).clone());
        let result = Lg::results_for(&dest_ty);
        let op = if self.pack {
            let padding_value: Vec<ValueId> = self.padding.into_iter().collect();
            let parts = linalg::PackOpParts { source: self.source, dest: self.dest, padding_value_ty: types(b, &padding_value), padding_value, inner_tiles, source_ty, dest_ty, inner_tiles_ty: Type::Index, result };
            rw.create(linalg::PackOp { outer_dims_perm, inner_dims_pos, static_inner_tiles }, linalg::PackOp::state(parts, self.attrs.clone(), None))
        } else {
            let parts = linalg::UnPackOpParts { source: self.source, dest: self.dest, inner_tiles, source_ty, dest_ty, inner_tiles_ty: Type::Index, result };
            rw.create(linalg::UnPackOp { outer_dims_perm, inner_dims_pos, static_inner_tiles }, linalg::UnPackOp::state(parts, self.attrs.clone(), None))
        };
        rw.ssa().result(op, 0)
    }

    pub(super) fn same_layout(&self, o: &Self) -> bool {
        self.inner == o.inner && (self.outer == o.outer || (Lg::is_identity(&self.outer) && Lg::is_identity(&o.outer)))
    }

    pub(super) fn same_tiles<O: LinalgRegistry<'a>>(&self, b: &SSA<'a, O>, o: &Self) -> bool {
        self.tiles.len() == o.tiles.len() && self.tiles.iter().zip(&o.tiles).all(|(x, y)| same_int_or_value(b, *x, *y))
    }

    fn requires_padding<O: LinalgRegistry<'a>>(&self, b: &SSA<'a, O>, input: &[i64], output: &[i64]) -> bool {
        let mut tiles = output[..input.len()].to_vec();
        if !self.outer.is_empty() {
            tiles = Lg::permute(&tiles, &Lg::invert(&self.outer));
        }
        self.inner.iter().zip(&self.tiles).any(|(pos, tile)| {
            let pos = *pos as usize;
            if input[pos] == Dim::DYNAMIC {
                return false;
            }
            match ofr_int(b, *tile) {
                Some(c) => input[pos] % c != 0,
                None => tiles[pos] != Dim::DYNAMIC && input[pos] % tiles[pos] != 0,
            }
        })
    }

    pub(super) fn padding_not_needed<O: LinalgRegistry<'a>>(&self, b: &SSA<'a, O>) -> bool {
        let (Some(src), Some(dst)) = (Lg::dims(b.value_type(self.source)), Lg::dims(b.value_type(self.dest))) else { return false };
        let unit_or_static = self.inner.iter().zip(&self.tiles).all(|(p, t)| src[*p as usize] != Dim::DYNAMIC || matches!(t, Ofr::C(1)));
        !self.tiles.iter().any(|t| matches!(t, Ofr::V(_))) && unit_or_static && !self.requires_padding(b, &src, &dst)
    }

    pub(super) fn infer_static<O: LinalgRegistry<'a>>(&self, b: &SSA<'a, O>) -> Option<(Vec<i64>, Vec<i64>)> {
        let (mut src, mut dst) = (Lg::dims(b.value_type(self.source))?, Lg::dims(b.value_type(self.dest))?);
        let inv = if self.outer.is_empty() { Vec::new() } else { Lg::invert(&self.outer) };
        let mut changed = false;
        for i in 0..if self.pack { src.len() } else { dst.len() } {
            if self.inner.contains(&(i as i64)) {
                continue;
            }
            let (mut sp, mut dp) = (i, i);
            if !inv.is_empty() {
                if self.pack {
                    dp = inv[sp] as usize;
                } else {
                    sp = inv[dp] as usize;
                }
            }
            if (src[sp] == Dim::DYNAMIC) == (dst[dp] == Dim::DYNAMIC) {
                continue;
            }
            let size = if src[sp] == Dim::DYNAMIC { dst[dp] } else { src[sp] };
            src[sp] = size;
            dst[dp] = size;
            changed = true;
        }
        changed.then_some((src, dst))
    }

    pub(super) fn can_fold_slice<O: LinalgRegistry<'a>>(&self, b: &SSA<'a, O>, slice: OpId) -> bool {
        let (Some(st), Some(dest), Some(src)) = (Lg::dims(b.value_type(b.result(slice, 0))), Lg::dims(b.value_type(self.dest)), Lg::dims(b.value_type(self.source))) else { return false };
        if st.len() != dest.len() {
            return false;
        }
        let Some([o, _, t]) = slice_lists(b, slice) else { return false };
        if !o.iter().all(|x| ofr_int(b, *x) == Some(0)) || !t.iter().all(|x| ofr_int(b, *x) == Some(1)) {
            return false;
        }
        let mut outer = src[..dest.len()].to_vec();
        if !self.outer.is_empty() {
            outer = Lg::permute(&outer, &Lg::invert(&self.outer));
        }
        let tiled = self.inner.iter().zip(&self.tiles).all(|(pos, tile)| {
            let (p, tile) = (*pos as usize, if let Ofr::C(c) = tile { *c } else { Dim::DYNAMIC });
            st[p] != Dim::DYNAMIC && outer[p] != Dim::DYNAMIC && tile != Dim::DYNAMIC && outer[p] * tile - st[p] < tile
        });
        tiled && (0..outer.len()).filter(|p| !self.inner.contains(&(*p as i64))).all(|p| outer[p] != Dim::DYNAMIC && outer[p] == st[p])
    }
}

/// A `tensor.cast` of `v` to `ty`, at the insertion point
pub(super) fn tensor_cast<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, ty: Type<'a>) -> ValueId {
    let parts = tensor::CastOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), dest: ty };
    rw.put(tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), None))
}

/// `op` replaced by a `tensor.cast` of `v` to `ty`
pub(super) fn replace_with_cast<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, v: ValueId, ty: Type<'a>) {
    let parts = tensor::CastOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), dest: ty };
    rw.replace_with(op, tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), None));
}

/// Where the block arguments and the yield of a structured op made here are: at the operands'
/// locations, or unknown
#[derive(Clone, Copy)]
pub(super) enum RegionLocs {
    Operands,
    Unknown,
}

/// The body of structured op `op` (made at the insertion point, its region empty): a block of
/// one argument per operand (its element type) yielding the first
fn yield_first<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, locs: RegionLocs) -> Vec<ValueId> {
    let unknown = || Some(Str::Borrowed(mlircontext::UNKNOWN_LOC));
    let b = rw.ssa();
    let args: Vec<(Type<'a>, Option<Str<'a>>)> = b
        .operands(op)
        .iter()
        .map(|v| {
            let loc = match locs {
                RegionLocs::Operands => b.value_loc(*v).cloned(),
                RegionLocs::Unknown => unknown(),
            };
            (b.value_type(*v).element_type().clone(), loc)
        })
        .collect();
    let yield_loc = match locs {
        RegionLocs::Operands => b.loc(op).cloned(),
        RegionLocs::Unknown => unknown(),
    };
    let r = b.region(op, 0);
    let blk = rw.create_block(r, &[]);
    let first = rw.modify(op, |s| {
        let mut first = None;
        for (t, l) in args {
            let a = s.add_arg(blk, t, l);
            first.get_or_insert(a);
        }
        first.expect("an operand")
    });
    rw.set_end(blk);
    let parts = linalg::YieldParts { values: vec![first], values_ty: vec![rw.ssa().value_type(first).clone()] };
    rw.create(linalg::Yield::default(), linalg::Yield::state(parts, Vec::new(), yield_loc));
    rw.set_after(op);
    rw.ssa().results(op).to_vec()
}

/// A region id for the parts of an op made at the insertion point (state makes the op's regions
/// empty whatever ids it is given): the region of the insertion point
pub(super) fn any_region<'a, O: LinalgRegistry<'a>>(rw: &Rewriter<'_, 'a, O>) -> mlircontext::RegionId {
    let b = rw.ssa();
    let block = match rw.insertion().expect("an insertion point") {
        At::Before(o) | At::After(o) => b.parent_block(o).expect("placed"),
        At::Start(k) | At::End(k) => k,
    };
    b.block_parent(block).expect("in a region")
}

/// A `linalg.fill` of `init` with `value`, at the insertion point
pub(super) fn fill<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: ValueId, init: ValueId) -> Vec<ValueId> {
    let region = any_region(rw);
    let b = rw.ssa();
    let (vt, it) = (b.value_type(value).clone(), b.value_type(init).clone());
    let parts = linalg::FillParts { inputs: vec![value], outputs: vec![init], region, inputs_ty: vec![vt], outputs_ty: vec![it.clone()], result_tensors: Lg::results_for(&it) };
    let op = rw.create(linalg::Fill::default(), linalg::Fill::state(parts, Vec::new(), None));
    yield_first(rw, op, RegionLocs::Unknown)
}

/// A `linalg.copy` of `input` into `init`, at the insertion point
pub(super) fn copy<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, input: ValueId, init: ValueId) -> Vec<ValueId> {
    let region = any_region(rw);
    let b = rw.ssa();
    let (vt, it) = (b.value_type(input).clone(), b.value_type(init).clone());
    let parts = linalg::CopyParts { inputs: vec![input], outputs: vec![init], region, inputs_ty: vec![vt], outputs_ty: vec![it.clone()], result_tensors: Lg::results_for(&it) };
    let op = rw.create(linalg::Copy::default(), linalg::Copy::state(parts, Vec::new(), None));
    yield_first(rw, op, RegionLocs::Unknown)
}

/// A `linalg.transpose` of `input` into `init` by `perm`, at the insertion point
pub(super) fn transpose<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, input: ValueId, init: ValueId, perm: &[i64]) -> Vec<ValueId> {
    let region = any_region(rw);
    let b = rw.ssa();
    let (vt, it) = (b.value_type(input).clone(), b.value_type(init).clone());
    let parts = linalg::TransposeParts { input, init, region, input_ty: vt, init_ty: it.clone(), result: Lg::results_for(&it) };
    let op = rw.create(linalg::Transpose { permutation: Attribute::dense_i64(perm) }, linalg::Transpose::state(parts, Vec::new(), None));
    yield_first(rw, op, RegionLocs::Operands)
}

/// A `linalg.broadcast` of `input` into `init` over `dims`, at the insertion point
pub(super) fn broadcast<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, input: ValueId, init: ValueId, dims: &[i64]) -> Vec<ValueId> {
    let region = any_region(rw);
    let b = rw.ssa();
    let (vt, it) = (b.value_type(input).clone(), b.value_type(init).clone());
    let parts = linalg::BroadcastParts { input, init, region, input_ty: vt, init_ty: it.clone(), result: Lg::results_for(&it) };
    let op = rw.create(linalg::Broadcast { dimensions: Attribute::dense_i64(dims) }, linalg::Broadcast::state(parts, Vec::new(), None));
    yield_first(rw, op, RegionLocs::Operands)
}

/// The size of `v`'s dimension `i`, a `tensor.dim` at the insertion point
pub(super) fn tensor_dim<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, i: usize) -> ValueId {
    let index = rw.put(arith::Constant { value: Attribute::index(i as i64) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None));
    let parts = tensor::DimOpParts { source: v, index, source_ty: rw.ssa().value_type(v).clone(), index_ty: Type::Index, result: Type::Index };
    rw.put(tensor::DimOp::default(), tensor::DimOp::state(parts, Vec::new(), None))
}

/// A `tensor.empty` of sizes `sizes` and element type `elem`, at the insertion point
pub(super) fn empty<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, sizes: &[Ofr], elem: Type<'a>) -> ValueId {
    let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
    let dynamic_sizes: Vec<ValueId> = sizes.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
    let parts = tensor::EmptyOpParts { dynamic_sizes, dynamic_sizes_ty: Type::Index, result: Lg::tensor(&dims, elem) };
    rw.put(tensor::EmptyOp::default(), tensor::EmptyOp::state(parts, Vec::new(), None))
}

/// A copy of structured op `op` before it, of `operands` and result types `tys`
pub(super) fn clone_linalg<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, operands: &[ValueId], tys: &[Type<'a>]) -> OpId {
    rw.set_before(op);
    let new = rw.clone_op(op, &mut Mapping::new());
    rw.modify(new, |s| {
        for (i, v) in operands.iter().enumerate() {
            s.set_operand(new, i, *v);
        }
        for (r, t) in s.results(new).to_vec().into_iter().zip(tys) {
            s.set_value_type(r, t.clone());
        }
    });
    new
}

/// A structured op of equal maps whose body only yields its own arguments: gone, its results its
/// operands (cast where their types differ) (upstream `EraseIdentityLinalgOp`)
pub(super) fn erase_identity<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(maps) = indexing_maps(b, op) else { return false };
    if maps.windows(2).any(|w| w[0] != w[1]) {
        return false;
    }
    let Some(blk) = b.blocks(b.region(op, 0)).first().copied() else { return false };
    let Some(y) = b.first_op(blk).filter(|_| b.block_len(blk) == 1) else { return false };
    if !b.is::<linalg::Yield<'a>>(y) {
        return false;
    }
    let own_arg = |v: ValueId| match b.def(v) {
        Def::Arg(k, i) if k == blk => Some(i as usize),
        _ => None,
    };
    if pure_buffer(b, op) {
        let ops = b.operands(op);
        if ops.len() != 2 || dps_inits(b, op) != Some(1..2) || ops[0] != ops[1] || b.operands(y).first().and_then(|v| own_arg(*v)).is_none() {
            return false;
        }
        rw.erase_op(op);
        return true;
    }
    if !pure_tensor(b, op) {
        return false;
    }
    let yielded = b.operands(y).to_vec();
    let mut picks = Vec::new();
    for (k, v) in yielded.into_iter().enumerate() {
        let (Some(n), Some(r)) = (own_arg(v), b.results(op).get(k)) else { return false };
        let arg = b.operand(op, n);
        picks.push((arg, b.value_type(arg).clone(), b.value_type(*r).clone()));
    }
    if picks.len() != b.results(op).len() {
        return false;
    }
    if picks.iter().any(|(_, at, rt)| at != rt && !(Lg::sparse(at) || Lg::sparse(rt)) && !Lg::cast_compatible(at, rt)) {
        return false;
    }
    rw.set_before(op);
    let mut out = Vec::new();
    for (arg, at, rt) in picks {
        out.push(if at == rt {
            arg
        } else if Lg::sparse(&at) || Lg::sparse(&rt) {
            let parts = sparse_tensor::ConvertOpParts { source: arg, source_ty: at, dest: rt };
            rw.put(sparse_tensor::ConvertOp::default(), sparse_tensor::ConvertOp::state(parts, Vec::new(), None))
        } else {
            tensor_cast(rw, arg, rt)
        });
    }
    rw.replace_op(op, &out);
    true
}

/// `op` (a pure-tensor op of a splat constant) replaced by the constant of its result type
pub(super) fn splat_through<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, static_only: bool) -> bool {
    let b = rw.ssa();
    let Some(&r) = b.results(op).first() else { return false };
    if !pure_tensor(b, op) {
        return false;
    }
    let Some(k) = constant_of(b, b.operand(op, 0)).and_then(|a| Const::try_from(&a).ok()).filter(|k| k.elements && k.is_splat()) else { return false };
    let ty = b.value_type(r).clone();
    if static_only && !Lg::static_shape(&ty) {
        return false;
    }
    let value: Attribute<'a> = Const::splat(k.values[0], ty.clone()).into();
    rw.replace_with(op, arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None));
    true
}

/// A `linalg.pack` / `linalg.unpack` of foldable casts made of their sources, its tiles made
/// static where the packed type says (upstream `FoldTensorCastPackOp` / `...UnPackOp`)
pub(super) fn relayout_cast<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    if b.results(op).is_empty() {
        return false;
    }
    let foldable = |v: &ValueId| !matches!(b.def(*v), Def::Arg(..)) && foldable_cast(b, *v).is_some();
    if !b.operands(op).iter().any(foldable) {
        return false;
    }
    let through = |v: ValueId| foldable_cast(b, v).map_or(v, |c| b.operand(c, 0));
    let Some(mut r) = Relayout::of(b, op) else { return false };
    (r.source, r.dest) = (through(r.source), through(r.dest));
    let packed = Lg::dims(b.value_type(if r.pack { r.dest } else { r.source })).unwrap_or_default();
    let tail = &packed[packed.len() - r.tiles.len()..];
    r.tiles = tail.iter().zip(&r.tiles).map(|(s, t)| if *s == Dim::DYNAMIC || matches!(t, Ofr::C(_)) { *t } else { Ofr::C(*s) }).collect();
    if r.tiles.iter().any(|t| matches!(t, Ofr::C(0))) {
        return false;
    }
    let old = result_ty(b, op);
    rw.set_before(op);
    let mut new = r.create(rw);
    if *rw.ssa().value_type(new) != old {
        new = tensor_cast(rw, new, old);
    }
    rw.replace_op(op, &[new]);
    true
}

/// `linalg.pack`'s canonicalization (upstream `PackOp::canonicalize`)
pub(super) fn pack_canonicalize<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(p) = Relayout::of(b, op) else { return false };
    let dest_ty = b.value_type(p.dest).clone();
    if let Some(u) = def_of::<O, linalg::UnPackOp<'a>>(b, p.source)
        && let Some(q) = Relayout::of(b, u)
        && *b.value_type(q.source) == dest_ty
        && p.padding.is_none()
        && p.same_layout(&q)
        && p.same_tiles(b, &q)
    {
        rw.replace_op(op, &[q.source]);
        return true;
    }
    if p.padding.is_some() && p.padding_not_needed(b) {
        // the padding value is operand group 2
        rw.modify(op, |s| s.set_operand_group(op, 2, &[]));
        return true;
    }
    let Some((src, dst)) = p.infer_static(b) else { return false };
    let src_ty = b.value_type(p.source).clone();
    let r = b.result(op, 0);
    rw.set_before(op);
    let source = if Lg::dims(&src_ty).as_ref() != Some(&src) { tensor_cast(rw, p.source, Lg::with_dims(&src_ty, &src)) } else { p.source };
    let update = Lg::dims(&dest_ty).as_ref() != Some(&dst);
    let dest = if update { tensor_cast(rw, p.dest, Lg::with_dims(&dest_ty, &dst)) } else { p.dest };
    let ty = rw.ssa().value_type(dest).clone();
    rw.modify(op, |s| {
        s.set_operand(op, 0, source);
        s.set_operand(op, 1, dest);
        s.set_value_type(r, ty);
    });
    if update {
        rw.set_after(op);
        let c = tensor_cast(rw, r, dest_ty);
        let cast = rw.ssa().defining_op(c);
        rw.replace_uses_if(r, c, |u| Some(u.op) != cast);
    }
    true
}

/// `linalg.unpack`'s canonicalization (upstream `UnPackOp::canonicalize`); not yet: an unpack
/// into the result of a destination-style op made into its init (DestinationStyleOpInterface)
/// but for the ops whose inits are known here
pub(super) fn unpack_canonicalize<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let Some(u) = Relayout::of(b, op) else { return false };
    if let Some(p) = def_of::<O, linalg::PackOp<'a>>(b, u.source) {
        let Some(q) = Relayout::of(b, p) else { return false };
        if b.value_type(q.source) != b.value_type(u.dest) || q.padding.is_some() || !q.same_layout(&u) || !q.same_tiles(b, &u) {
            return false;
        }
        rw.replace_op(op, &[q.source]);
        return true;
    }
    if let Some(d) = b.defining_op(u.dest)
        && let (Def::Result(_, n), Some(inits)) = (b.def(u.dest), dps_inits(b, d))
    {
        let init = b.operand(d, inits.start + n as usize);
        rw.set_operand(op, 1, init);
        return true;
    }
    let Some(&r) = b.results(op).first() else { return false };
    if let [user] = b.uses(r)
        && b.is::<tensor::ExtractSliceOp<'a>>(user.op)
        && u.can_fold_slice(b, user.op)
    {
        let user = user.op;
        let Some(lists) = slice_lists(b, user) else { return false };
        let sizes: Vec<i64> = lists[1].iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        let ty = Lg::tensor(&sizes, b.value_type(u.dest).element_type().clone());
        rw.set_before(op);
        let s = super::super::_slice::extract_slice(rw, u.dest, &lists, ty.clone());
        rw.modify(op, |x| {
            x.set_operand(op, 1, s);
            x.set_value_type(r, ty);
        });
        rw.replace_op(user, &[r]);
        return true;
    }
    let Some((src, dst)) = u.infer_static(b) else { return false };
    let (src_ty, dest_ty, old) = (b.value_type(u.source).clone(), b.value_type(u.dest).clone(), b.value_type(r).clone());
    rw.set_before(op);
    let source = if Lg::dims(&src_ty).as_ref() != Some(&src) { tensor_cast(rw, u.source, Lg::with_dims(&src_ty, &src)) } else { u.source };
    let dest = if Lg::dims(&dest_ty).as_ref() != Some(&dst) { tensor_cast(rw, u.dest, Lg::with_dims(&dest_ty, &dst)) } else { u.dest };
    let new = Relayout { source, dest, attrs: Vec::new(), ..u }.create(rw);
    replace_with_cast(rw, op, new, old);
    true
}

/// The linalg ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LinalgFold {
    Transpose,
    Index,
    Relayout,
    /// A structured op (but a transpose, broadcast, map or reduce): its memref casts folded
    Structured,
}

pub(super) struct Folder<'b, 'a, O> {
    pub(super) b: &'b mut SSA<'a, O>,
    pub(super) op: OpId,
    pub(super) c: Operands<'b, 'a>,
}

impl<'a, O: LinalgRegistry<'a>> Folder<'_, 'a, O> {
    pub(super) fn fold(&mut self, kind: LinalgFold) -> FoldResult<'a> {
        let (b, op, c) = (&mut *self.b, self.op, self.c);
        match kind {
            LinalgFold::Transpose => {
                let input = b.operand(op, 0);
                let p = dense_i64(b, op, "permutation");
                if Lg::is_tensor(b.value_type(input)) && Lg::is_identity(&p) { Folded::Value(input).into() } else { FoldResult::Failed }
            }
            LinalgFold::Index => {
                let ranges = b.parent_op(op).filter(|p| is_linalg_op(b, *p)).and_then(|p| static_loop_ranges(b, p));
                let dim = b.get::<linalg::IndexOp<'a>>(op).and_then(|i| Lg::int(Some(&i.dim)));
                match (ranges, dim) {
                    (Some(r), Some(d)) if r.get(d as usize) == Some(&1) => Folded::Attr(Attribute::index(0)).into(),
                    _ => FoldResult::Failed,
                }
            }
            LinalgFold::Relayout => {
                let Some(&r) = b.results(op).first() else { return FoldResult::Failed };
                let rt = b.value_type(r).clone();
                let Some(k) = c.first().and_then(Option::as_ref).and_then(|a| Const::try_from(a).ok()).filter(|k| k.elements && k.is_splat()) else { return FoldResult::Failed };
                let pad = Relayout::of(b, op).and_then(|r| r.padding).and_then(|_| c.get(2).and_then(Option::as_ref));
                if !Lg::static_shape(&rt) || pad.is_some_and(|p| Const::try_from(p).ok().is_none_or(|p| p.values != k.values || &p.ty != k.ty.element_type())) {
                    return FoldResult::Failed;
                }
                Folded::Attr(Const { ty: rt, ..k }.into()).into()
            }
            LinalgFold::Structured => {
                let mut changed = false;
                for i in 0..b.operands(op).len() {
                    let v = b.operand(op, i);
                    let Some(cast) = def_of::<O, memref::CastOp<'a>>(b, v) else { continue };
                    let src = b.operand(cast, 0);
                    if memref_cast_foldable(b.value_type(src), b.value_type(v)) {
                        b.set_operand(op, i, src);
                        changed = true;
                    }
                }
                if changed { FoldResult::InPlace } else { FoldResult::Failed }
            }
        }
    }
}

// ---- the patterns linalg adds to any structured op and to tensor ops ----

/// `EraseDeadLinalgOp`: a structured op on a memref of a zero dim goes
pub struct EraseDeadLinalgOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for EraseDeadLinalgOp {
    const NAME: &'static str = "EraseDeadLinalgOp";

    fn matches(op: &O) -> bool {
        mlircontext::Registry::spec(op).traits.set.linalg_op
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !b.operands(op).iter().any(|v| Lg::is_memref(b.value_type(*v)) && Lg::dims(b.value_type(*v)).is_some_and(|d| d.contains(&0))) {
            return false;
        }
        rw.erase_op(op);
        true
    }
}

/// `FoldTensorCastConsumerOp`: a cast to a more static type of a structured op's result made
/// that op's result type, its init cast instead (for the ops whose inits are known here)
pub struct FoldTensorCastConsumerOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldTensorCastConsumerOp {
    const NAME: &'static str = "FoldTensorCastConsumerOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !preserves_static(b.value_type(b.operand(op, 0)), b.value_type(b.result(op, 0))) {
            return false;
        }
        let src = b.operand(op, 0);
        let Some(l) = b.defining_op(src).filter(|l| is_linalg_op(b, *l)) else { return false };
        let (Some(inits), Def::Result(_, n)) = (dps_inits(b, l), b.def(src)) else { return false };
        if b.parent_block(op) != b.parent_block(l) {
            return false;
        }
        let n = n as usize;
        let (rt, old) = (result_ty(b, op), b.value_type(src).clone());
        let mut operands = b.operands(l).to_vec();
        let mut tys = types(b, b.results(l));
        tys[n] = rt.clone();
        rw.set_before(l);
        operands[inits.start + n] = tensor_cast(rw, operands[inits.start + n], rt);
        let new = clone_linalg(rw, l, &operands, &tys);
        let mut results = rw.ssa().results(new).to_vec();
        let result = results[n];
        rw.set_after(new);
        results[n] = tensor_cast(rw, result, old);
        rw.replace_op(l, &results);
        rw.replace_op(op, &[result]);
        true
    }
}

/// `InferStaticShapeOfOperands`: the dims of a pure-tensor structured op's operands known static
/// from another operand through projected-permutation maps cast to (for the ops whose maps and
/// inits are known here)
pub struct InferStaticShapeOfOperands;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for InferStaticShapeOfOperands {
    const NAME: &'static str = "InferStaticShapeOfOperands";

    fn matches(op: &O) -> bool {
        mlircontext::Registry::spec(op).traits.set.linalg_op
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !pure_tensor(b, op) {
            return false;
        }
        let (Some(maps), Some(inits)) = (indexing_maps(b, op), dps_inits(b, op)) else { return false };
        if !maps.iter().all(Lg::projected_permutation) {
            return false;
        }
        let operands = b.operands(op).to_vec();
        let mut known: Vec<(u32, i64)> = Vec::new();
        for (v, m) in operands.iter().zip(&maps) {
            if Lg::is_scalar(b.value_type(*v)) {
                continue;
            }
            for (s, e) in Lg::dims(b.value_type(*v)).unwrap_or_default().into_iter().zip(&m.results) {
                if let AffineExpr::Dim(d) = e
                    && s != Dim::DYNAMIC
                    && !known.iter().any(|k| k.0 == *d)
                {
                    known.push((*d, s));
                }
            }
        }
        let mut casts: Vec<Option<Type<'a>>> = Vec::new();
        let mut tys = Vec::new();
        for (k, (v, m)) in operands.iter().zip(&maps).enumerate() {
            let t = b.value_type(*v).clone();
            if Lg::is_scalar(&t) {
                casts.push(None);
                continue;
            }
            let dims = Lg::dims(&t).unwrap_or_default();
            let init = inits.contains(&k);
            if init && !dims.contains(&Dim::DYNAMIC) {
                tys.push(t);
                casts.push(None);
                continue;
            }
            let mut need = false;
            let shape: Vec<i64> = dims
                .iter()
                .zip(&m.results)
                .map(|(s, e)| match (s, e) {
                    (&Dim::DYNAMIC, AffineExpr::Dim(d)) => known.iter().find(|k| k.0 == *d).map_or(Dim::DYNAMIC, |k| {
                        need = true;
                        k.1
                    }),
                    _ => *s,
                })
                .collect();
            let nt = Lg::with_dims(&t, &shape);
            casts.push(need.then(|| nt.clone()));
            if init {
                tys.push(nt);
            }
        }
        if casts.iter().all(Option::is_none) {
            return false;
        }
        rw.set_before(op);
        let mut new_ops = Vec::new();
        for (v, c) in operands.into_iter().zip(casts) {
            new_ops.push(match c {
                Some(t) => tensor_cast(rw, v, t),
                None => v,
            });
        }
        let new = clone_linalg(rw, op, &new_ops, &tys);
        rw.set_after(new);
        let mut repl = Vec::new();
        for (o, n) in rw.ssa().results(op).to_vec().into_iter().zip(rw.ssa().results(new).to_vec()) {
            let ot = rw.ssa().value_type(o).clone();
            repl.push(if *rw.ssa().value_type(n) != ot { tensor_cast(rw, n, ot) } else { n });
        }
        rw.replace_op(op, &repl);
        true
    }
}

/// `FoldConcatsOfFill`: a concat of fills of one value a fill of the concat of their inits
pub struct FoldConcatsOfFill;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldConcatsOfFill {
    const NAME: &'static str = "FoldConcatsOfFill";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ins = b.operands(op);
        let Some(first) = ins.first().and_then(|v| def_of::<O, linalg::Fill<'a>>(b, *v)) else { return false };
        let value = b.operand(first, 0);
        let mut outs = vec![b.operand(first, 1)];
        for v in &ins[1..] {
            let Some(f) = def_of::<O, linalg::Fill<'a>>(b, *v).filter(|f| same_fold_result(b, b.operand(*f, 0), value)) else { return false };
            outs.push(b.operand(f, 1));
        }
        let Some(concat) = b.get::<tensor::ConcatOp<'a>>(op).cloned() else { return false };
        let Some(ty) = Lg::int(Some(&concat.dim)).and_then(|d| concat_type(b, &outs, d as usize)) else { return false };
        let parts = tensor::ConcatOpParts { inputs_ty: types(b, &outs), inputs: outs, result: ty };
        rw.set_before(op);
        let c = rw.put(concat, tensor::ConcatOp::state(parts, Vec::new(), None));
        let f = fill(rw, value, c);
        rw.replace_op(op, &f);
        true
    }
}

/// `FoldFillWithTensorExtract`: an element of a fill its value
pub struct FoldFillWithTensorExtract;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithTensorExtract {
    const NAME: &'static str = "FoldFillWithTensorExtract";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(f) = def_of::<O, linalg::Fill<'a>>(b, b.operand(op, 0)) else { return false };
        let v = b.operand(f, 0);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `FoldFillWithPad`: a pad of a fill with its value a fill of an empty tensor of the padded sizes
pub struct FoldFillWithPad;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithPad {
    const NAME: &'static str = "FoldFillWithPad";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let Some(f) = def_of::<O, linalg::Fill<'a>>(b, src) else { return false };
        let Some(value) = constant_padding(b, op).filter(|v| *v == b.operand(f, 0)) else { return false };
        let rt = result_ty(b, op);
        let Some(dims) = Lg::dims(&rt) else { return false };
        let [low, high] = pad_lists(b, op);
        rw.set_before(op);
        let sum = AffineMap { dims: 3, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1)).add(AffineExpr::Dim(2))] };
        let mut sizes = Vec::new();
        for (i, d) in dims.iter().enumerate() {
            if *d != Dim::DYNAMIC {
                sizes.push(Ofr::C(*d));
                continue;
            }
            let dim = tensor_dim(rw, src, i);
            sizes.push(folded_apply(rw, &sum, &[Ofr::V(dim), low[i], high[i]]));
        }
        let e = empty(rw, &sizes, rt.element_type().clone());
        let mut r = fill(rw, value, e)[0];
        if *rw.ssa().value_type(r) != rt {
            r = tensor_cast(rw, r, rt);
        }
        rw.replace_op(op, &[r]);
        true
    }
}

/// A reshape `op` of a fill as a fill of the reshape (`collapse` or not) of the fill's init
fn fill_reshape<'a, O: LinalgRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, collapse: bool) -> bool {
    let b = rw.ssa();
    let Some(f) = def_of::<O, linalg::Fill<'a>>(b, b.operand(op, 0)) else { return false };
    let (value, init) = (b.operand(f, 0), b.operand(f, 1));
    let src_ty = b.value_type(init).clone();
    let result = result_ty(b, op);
    rw.set_before(op);
    let r = if collapse {
        let Some(c) = rw.ssa().get::<tensor::CollapseShapeOp<'a>>(op).cloned() else { return false };
        rw.put(c, tensor::CollapseShapeOp::state(tensor::CollapseShapeOpParts { src: init, src_ty, result }, Vec::new(), None))
    } else {
        let Some(e) = rw.ssa().get::<tensor::ExpandShapeOp<'a>>(op).cloned() else { return false };
        let output_shape = rw.ssa().operands(op)[1..].to_vec();
        rw.put(e, tensor::ExpandShapeOp::state(tensor::ExpandShapeOpParts { src: init, output_shape, src_ty, output_shape_ty: Type::Index, result }, Vec::new(), None))
    };
    let f = fill(rw, value, r);
    rw.replace_op(op, &f);
    true
}

/// `FoldFillWithCollapse` (upstream `FoldFillWithTensorReshape` of a collapse)
pub struct FoldFillWithCollapse;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithCollapse {
    const NAME: &'static str = "FoldFillWithCollapse";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fill_reshape(rw, op, true)
    }
}

/// `FoldFillWithExpand` (upstream `FoldFillWithTensorReshape` of an expand)
pub struct FoldFillWithExpand;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldFillWithExpand {
    const NAME: &'static str = "FoldFillWithExpand";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fill_reshape(rw, op, false)
    }
}

/// `FoldInsertPadIntoFill`: an insert of a pad into a fill of the pad's value (through disjoint
/// inserts) an insert of the pad's source at the offsets moved by the low padding
pub struct FoldInsertPadIntoFill;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldInsertPadIntoFill {
    const NAME: &'static str = "FoldInsertPadIntoFill";

    fn matches(op: &O) -> bool {
        Contains::<tensor::InsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(pad) = def_of::<O, tensor::PadOp<'a>>(b, b.operand(op, 0)) else { return false };
        let rank = |v: ValueId| Lg::dims(b.value_type(v)).map_or(0, |d| d.len());
        let flat = |o: OpId| ["static_offsets", "static_sizes", "static_strides"].map(|n| dense_i64(b, o, n));
        if rank(b.result(op, 0)) != rank(b.operand(op, 0)) {
            return false;
        }
        let [io, is, it] = flat(op);
        let mut first = b.operand(op, 1);
        while let Some(prev) = def_of::<O, tensor::InsertSliceOp<'a>>(b, first) {
            if rank(b.result(prev, 0)) != rank(b.operand(prev, 0)) {
                return false;
            }
            let [po, ps, pt] = flat(prev);
            let disjoint = (0..rank(b.result(prev, 0))).any(|i| {
                if [io[i], is[i], it[i], po[i], ps[i], pt[i]].contains(&Dim::DYNAMIC) {
                    return false;
                }
                let (pe, ne) = (po[i] + (ps[i] - 1) * pt[i], io[i] + (is[i] - 1) * it[i]);
                pe < io[i] || ne < po[i]
            });
            if !disjoint {
                break;
            }
            first = b.operand(prev, 1);
        }
        let Some(f) = def_of::<O, linalg::Fill<'a>>(b, first) else { return false };
        if constant_padding(b, pad) != Some(b.operand(f, 0)) {
            return false;
        }
        let [low, _] = pad_lists(b, pad);
        let Some([offsets, _, strides]) = slice_lists(b, op) else { return false };
        let (psrc, dst) = (b.operand(pad, 0), b.operand(op, 1));
        let pdims = Lg::dims(b.value_type(psrc)).unwrap_or_default();
        rw.set_before(op);
        let add = AffineMap { dims: 0, syms: 2, results: vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1))] };
        let mut new_offsets = Vec::new();
        for (l, o) in low.iter().zip(&offsets) {
            new_offsets.push(folded_apply(rw, &add, &[*l, *o]));
        }
        let mut sizes = Vec::new();
        for (i, d) in pdims.iter().enumerate() {
            sizes.push(if *d == Dim::DYNAMIC { Ofr::V(tensor_dim(rw, psrc, i)) } else { Ofr::C(*d) });
        }
        super::super::_slice::replace_insert_like(rw, op, psrc, dst, &[new_offsets, sizes, strides])
    }
}
