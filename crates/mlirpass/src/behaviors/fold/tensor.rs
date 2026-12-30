//! tensor 方言的折叠（MLIR `TensorOps.cpp`）。折出的常量用 `arith.constant` 物化，complex 标量用 `complex.constant`（tensor 方言的 `materializeConstant`）

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{ApInt, Const, Scalar, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{arith,  tensor};

use super::arith::konst;
use super::{Fold,  Folded};

impl<'a> Fold<'a> for tensor::DimOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let index = konst(ctx, c, 1).and_then(|x| x.scalar_i64())?;
        let shape = Shaped::of(ssa.value(self.source).ty(), ctx).and_then(|s| s.shape)?;
        let i = usize::try_from(index).ok().filter(|&i| i < shape.len())?;
        // 静态维
        if let Dim::Static(n) = shape[i] {
            return Some(alloc::vec![Folded::Attr(Const::int(ApInt::new(64, i128::from(n)), Ty::INDEX).into_attr(ctx))]);
        }
        let def = ssa.value(self.source).defining_op()?;
        // tensor.generate 的动态大小
        if let Some(g) = ssa.op(def).get::<tensor::GenerateOp>() {
            let k = shape[..i].iter().filter(|d| matches!(d, Dim::Dynamic)).count();
            return Some(alloc::vec![Folded::Value(*g.dynamic_extents.get(k)?)]);
        }
        // 不降秩的 tensor.extract_slice 的动态大小
        if let Some(s) = ssa.op(def).get::<tensor::ExtractSliceOp>() {
            let src_rank = Shaped::of(ssa.value(s.source).ty(), ctx).and_then(|s| s.shape)?.len();
            let sizes = Const::ints_of(ctx, s.static_sizes)?;
            if Shaped::of(s.result, ctx).and_then(|s| s.shape)?.len() == src_rank && sizes.get(i) == Some(&i64::MIN) {
                let k = sizes[..i].iter().filter(|&&x| x == i64::MIN).count();
                return Some(alloc::vec![Folded::Value(*s.sizes.get(k)?)]);
            }
        }
        None
    }

    /// `dim(cast(x))` → `dim(x)`：cast 的源不比结果少静态信息时（MLIR 的 `foldTensorCast`）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let source = foldable_cast_source(ssa, self.source)?;
        Some(Self { source, ..self.clone() })
    }
}

/// `v` 由 `tensor.cast` 得来、且 cast 的源至少和结果一样静态时，cast 的源（MLIR 的 `canFoldIntoConsumerOp`）
pub(super) fn foldable_cast_source(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    let ctx = ssa.ctx();
    let c = ssa.op(ssa.value(v).defining_op()?).get::<tensor::CastOp>()?;
    let (dest, src) = (Shaped::dims_of(ssa.value(v).ty(), ctx)?, Shaped::dims_of(ssa.value(c.source).ty(), ctx)?);
    let elem_ok = ctx.elem(ssa.value(v).ty()) == ctx.elem(ssa.value(c.source).ty());
    let more_static = dest.len() == src.len() && dest.iter().zip(&src).all(|(&d, &s)| d == Shaped::DYNAMIC || s != Shaped::DYNAMIC);
    (elem_ok && more_static).then_some(c.source)
}

/// 张量常量（splat 或逐元素）
fn elements<'c>(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<Const> {
    Const::elements(ctx, (*c.get(i)?)?)
}

/// 标量常量 `v`、元素类型 `ty`
fn scalar_attr(ctx: &Context, v: Scalar, ty: Ty) -> Folded {
    Folded::Attr(Const::scalar(v, ty.clone()).into_attr(ctx))
}

/// `v` 由 `arith.constant` 定义时的整数值
fn defined_int(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    let k = Const::of(ctx, ssa.op(ssa.value(v).defining_op()?).get::<arith::Constant>()?.value)?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

/// 两个下标相同：同一个值，或同一个整数常量（MLIR 比较 `getAsOpFoldResult`）
fn same_index(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId) -> bool {
    a == b || matches!((defined_int(ssa, a), defined_int(ssa, b)), (Some(x), Some(y)) if x == y)
}

impl<'a> Fold<'a> for tensor::ExtractOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let tensor_ty = ssa.value(self.tensor).ty();
        let elem = ctx.elem(tensor_ty);
        let whole = elements(ctx, c, 0);
        // splat 常量：直接是那个值
        if let Some(k) = &whole
            && k.values.len() == 1
        {
            return Some(alloc::vec![scalar_attr(ctx, k.values[0], elem)]);
        }
        let indices: Option<Vec<i64>> = (1..=self.indices.len()).map(|i| konst(ctx, c, i).and_then(|x| x.scalar_i64())).collect();
        if let Some(indices) = indices {
            let dims = Shaped::dims_of(tensor_ty, ctx)?;
            // 行主序的平铺下标
            let flat = |n: usize| -> Option<usize> {
                let mut at = 0i64;
                let mut stride = 1i64;
                for (i, &d) in dims.iter().enumerate().rev() {
                    at += indices.get(i)? * stride;
                    stride = stride.checked_mul(d)?;
                }
                usize::try_from(at).ok().filter(|&f| f < n)
            };
            // extract(from_elements(..))
            if let Some(f) = ssa.value(self.tensor).defining_op().and_then(|d| ssa.op(d).get::<tensor::FromElementsOp>()) {
                return Some(alloc::vec![Folded::Value(f.elements[flat(f.elements.len())?])]);
            }
            // 逐元素常量：取那一个（下标都在界内）
            if let Some(k) = &whole {
                let valid = indices.len() == dims.len() && indices.iter().zip(&dims).all(|(&i, &d)| i >= 0 && i < d);
                if valid {
                    return Some(alloc::vec![scalar_attr(ctx, k.at(flat(usize::MAX)?), elem)]);
                }
            }
        }
        // extract(insert(%s, %t[idx]), [idx]) → %s
        let ins = ssa.op(ssa.value(self.tensor).defining_op()?).get::<tensor::InsertOp>()?;
        let same = ssa.value(ins.scalar).ty() == self.result && ins.indices.len() == self.indices.len() && ins.indices.iter().zip(&self.indices).all(|(&a, &b)| same_index(ssa, a, b));
        same.then(|| alloc::vec![Folded::Value(ins.scalar)])
    }
}

/// 元素全是常量时折成张量常量（元素类型是整数、index、浮点或复数时）
impl<'a> Fold<'a> for tensor::FromElementsOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let elem = ctx.elem(self.result);
        if !matches!(ctx.ty_data(elem), TypeData::Integer { .. } | &TypeData::Index | TypeData::Float(_) | TypeData::Complex(_)) {
            return None;
        }
        let values: Option<Vec<Scalar>> = c
            .iter()
            .map(|a| {
                let k = Const::of(ctx, (*a)?)?;
                if k.elements {
                    return None;
                }
                k.values.first().copied()
            })
            .collect();
        let k = Const {
            ty: self.result.clone(),
            values: values?,
            elements: true};
        Some(alloc::vec![Folded::Attr(k.into_attr(ctx))])
    }
}

/// 往 splat 常量里插入同一个值：还是它
impl<'a> Fold<'a> for tensor::InsertOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let scalar = Const::of(ctx, (*c.first()?)?).filter(|k| !k.elements)?;
        let dest = elements(ctx, c, 1).filter(|k| k.values.len() == 1)?;
        let a = c.get(1)?.clone()?;
        (scalar.values.first() == dest.values.first()).then(|| alloc::vec![Folded::Attr(a.clone())])
    }
}

/// 有秩时折成秩
impl<'a> Fold<'a> for tensor::RankOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let n = Shaped::of(ssa.value(self.tensor).ty(), ctx).and_then(|s| s.shape)?.len();
        Some(alloc::vec![Folded::Attr(Const::int(ApInt::new(64, n as i128), Ty::INDEX).into_attr(ctx))])
    }
}

/// splat 常量换成静态的结果类型（MLIR 的 `reshapeConstantSource`）
fn reshape_splat(ctx: &Context, c: &[Option<Attr>], ty: Ty) -> Option<Folded> {
    let k = elements(ctx, c, 0).filter(|k| k.values.len() == 1)?;
    ctx.element_count(ty)?;
    Some(Folded::Attr(Const::splat(k.values[0], ty.clone()).into_attr(ctx)))
}

impl<'a> Fold<'a> for tensor::ReshapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if let Some(f) = reshape_splat(ctx, c, self.result) {
            return Some(alloc::vec![f]);
        }
        let source_ty = ssa.value(self.source).ty();
        if ssa.value(self.source).defining_op().is_some_and(|d| ssa.op(d).is::<tensor::ReshapeOp>()) || source_ty != self.result {
            return None;
        }
        let dims = Shaped::dims_of(source_ty, ctx)?;
        // 0 维、1 维且类型相同：什么也没做
        if dims.len() <= 1 {
            return Some(alloc::vec![Folded::Value(self.source)]);
        }
        // 形状来自 from_elements，逐维是同样的静态大小或 `tensor.dim %source, i`
        let f = ssa.op(ssa.value(self.shape).defining_op()?).get::<tensor::FromElementsOp>()?;
        let noop = f.elements.len() == dims.len()
            && f.elements.iter().enumerate().all(|(i, &e)| {
                if let Some(k) = defined_int(ssa, e) {
                    return k == dims[i];
                }
                ssa.value(e).defining_op()
                    .and_then(|d| ssa.op(d).get::<tensor::DimOp>())
                    .is_some_and(|d| d.source == self.source && defined_int(ssa, d.index) == Some(i as i64))
            });
        noop.then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// 源也是 `tensor.reshape` 时直接用它的源
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let inner = ssa.op(ssa.value(self.source).defining_op()?).get::<tensor::ReshapeOp>()?;
        Some(Self { source: inner.source, ..self.clone() })
    }
}

/// 常量标量、静态形状：折成 splat 常量
impl<'a> Fold<'a> for tensor::SplatOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let k = Const::of(ctx, (*c.first()?)?).filter(|k| !k.elements)?;
        if !matches!(ctx.ty_data(k.ty), TypeData::Integer { .. } | &TypeData::Index | TypeData::Float(_)) {
            return None;
        }
        ctx.element_count(self.aggregate)?;
        Some(alloc::vec![Folded::Attr(Const::splat(*k.values.first()?, self.aggregate.clone()).into_attr(ctx))])
    }
}

/// 源与结果类型相同的 cast 折成源（MLIR 里 `CastOpInterface` 的通用折叠 `foldCastInterfaceOp`）
impl<'a> Fold<'a> for tensor::CastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.source).ty() == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

/// 只有一个输入、类型与结果相同：就是它
impl<'a> Fold<'a> for tensor::ConcatOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        match *self.inputs {
            [x] if ssa.value(x).ty() == self.result => Some(alloc::vec![Folded::Value(x)]),
            _ => None}
    }
}

/// 一列切片参数的常量值：静态的直接取，动态的看第 `first` 个起的操作数是不是常量
fn mixed_ints(ctx: &Context, stat: Attr, first: usize, c: &[Option<Attr>]) -> Vec<Option<i64>> {
    let mut k = first;
    Const::ints_of(ctx, stat)
        .unwrap_or_default()
        .into_iter()
        .map(|x| {
            if x == i64::MIN {
                k += 1;
                konst(ctx, c, k - 1).and_then(|x| x.scalar_i64())
            } else {
                Some(x)
            }
        })
        .collect()
}

/// 偏移全 0、大小等于 `shape`、步长全 1（MLIR 的 `foldIdentityOffsetSizeAndStrideOpInterface`）
fn identity_slice(offsets: &[Option<i64>], sizes: &[Option<i64>], strides: &[Option<i64>], shape: &[i64]) -> bool {
    offsets.iter().all(|&o| o == Some(0)) && sizes.iter().zip(shape).all(|(&s, &d)| s == Some(d)) && strides.iter().all(|&t| t == Some(1))
}

impl<'a> Fold<'a> for tensor::ExtractSliceOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if let Some(f) = reshape_splat(ctx, c, self.result) {
            return Some(alloc::vec![f]);
        }
        let source_ty = ssa.value(self.source).ty();
        let (no, ns) = (self.offsets.len(), self.sizes.len());
        if source_ty == self.result {
            let offsets = mixed_ints(ctx, self.static_offsets, 1, c);
            let sizes = mixed_ints(ctx, self.static_sizes, 1 + no, c);
            let strides = mixed_ints(ctx, self.static_strides, 1 + no + ns, c);
            if identity_slice(&offsets, &sizes, &strides, &Shaped::dims_of(source_ty, ctx)?) {
                return Some(alloc::vec![Folded::Value(self.source)]);
            }
        }
        // extract_slice(insert_slice(%s, ..), 同样的切片) → %s
        let ins = ssa.op(ssa.value(self.source).defining_op()?).get::<tensor::InsertSliceOp>()?;
        let same = ssa.value(ins.source).ty() == self.result
            && ins.static_offsets == self.static_offsets
            && ins.static_sizes == self.static_sizes
            && ins.static_strides == self.static_strides
            && ins.offsets == self.offsets
            && ins.sizes == self.sizes
            && ins.strides == self.strides;
        same.then(|| alloc::vec![Folded::Value(ins.source)])
    }
}

impl<'a> Fold<'a> for tensor::InsertSliceOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let source_ty = ssa.value(self.source).ty();
        let (no, ns) = (self.offsets.len(), self.sizes.len());
        let sizes = mixed_ints(ctx, self.static_sizes, 2 + no, c);
        if source_ty == self.result && ctx.element_count(source_ty).is_some() {
            let offsets = mixed_ints(ctx, self.static_offsets, 2, c);
            let strides = mixed_ints(ctx, self.static_strides, 2 + no + ns, c);
            if identity_slice(&offsets, &sizes, &strides, &Shaped::dims_of(source_ty, ctx)?) {
                return Some(alloc::vec![Folded::Value(self.source)]);
            }
        }
        // insert_slice(extract_slice(%d, 切片), %d, 同样的切片) → %d
        if let Some(e) = ssa.value(self.source).defining_op().and_then(|d| ssa.op(d).get::<tensor::ExtractSliceOp>())
            && e.source == self.dest
            && same_slice(&e, self)
        {
            return Some(alloc::vec![Folded::Value(e.source)]);
        }
        // 大小有 0：什么也没插入
        if sizes.contains(&Some(0)) {
            return Some(alloc::vec![Folded::Value(self.dest)]);
        }
        None
    }

    /// 插入目标也是同样切片、同样源类型的 `insert_slice`：被整块覆盖，目标改用它的目标（MLIR 的 `foldInsertAfterInsertSlice`）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let prev = ssa.op(ssa.value(self.dest).defining_op()?).get::<tensor::InsertSliceOp>()?;
        let ok = ssa.value(prev.source).ty() == ssa.value(self.source).ty()
            && prev.static_offsets == self.static_offsets
            && prev.static_sizes == self.static_sizes
            && prev.static_strides == self.static_strides
            && prev.offsets == self.offsets
            && prev.sizes == self.sizes
            && prev.strides == self.strides;
        ok.then(|| Self { dest: prev.dest, ..self.clone() })
    }
}

/// 抽取切片与插入切片的偏移 / 大小 / 步长逐项相同（MLIR 的 `isSameAs`，比较 `OpFoldResult` 本身）
fn same_slice(e: &tensor::ExtractSliceOp, i: &tensor::InsertSliceOp) -> bool {
    e.static_offsets == i.static_offsets && e.static_sizes == i.static_sizes && e.static_strides == i.static_strides && e.offsets == i.offsets && e.sizes == i.sizes && e.strides == i.strides
}

/// 源与结果类型相同的 bitcast 折成源（`CastOpInterface` 的通用折叠）
impl<'a> Fold<'a> for tensor::BitcastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.source).ty() == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

/// 从 splat 常量里 gather：结果类型的 splat
impl<'a> Fold<'a> for tensor::GatherOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        Some(alloc::vec![reshape_splat(ctx, c, self.result)?])
    }
}

/// 重排的维分组
fn groups(ctx: &Context, a: Attr) -> Option<Vec<Vec<i64>>> {
    let AttrData::Array(gs) = ctx.attr_data(a) else { return None };
    gs.iter().map(|a| Const::ints_of(ctx, *a)).collect()
}

/// expand / collapse 共用的折叠（MLIR 的 `foldReshapeOp`）：类型不变 → 源；静态结果的张量常量 → 换形状；
/// 紧跟在反向重排之后、能抵消 → 最初的源。`inverse`：源由反向重排得来时的 (它的源, 它的分组属性, 它的结果类型)
fn fold_reshape(
    ssa: &StaticSingleAssignment<'_>,
    src: ValueId,
    result: Ty,
    reassociation: Attr,
    c: &[Option<Attr>],
    inverse: Option<(ValueId, Attr, Ty)>,
) -> Option<Vec<Folded>> {
    let ctx = ssa.ctx();
    if ssa.value(src).ty() == result {
        return Some(alloc::vec![Folded::Value(src)]);
    }
    if let Some(k) = elements(ctx, c, 0)
        && ctx.element_count(result).is_some()
    {
        return Some(alloc::vec![Folded::Attr(Const { ty: result.clone(), ..k }.into_attr(ctx))]);
    }
    let (inner_src, inner_reassoc, inner_result) = inverse?;
    let src_ty = ssa.value(inner_src).ty();
    if src_ty != result {
        return None;
    }
    let shape = Shaped::dims_of(src_ty, ctx)?;
    let dynamic = |s: &[i64]| s.iter().filter(|&&d| d == Shaped::DYNAMIC).count();
    if dynamic(&shape) < 2 {
        return Some(alloc::vec![Folded::Value(inner_src)]);
    }
    let gs = groups(ctx, reassociation)?;
    if groups(ctx, inner_reassoc)? != gs {
        return None;
    }
    if shape.len() < Shaped::dims_of(inner_result, ctx)?.len() {
        return Some(alloc::vec![Folded::Value(inner_src)]);
    }
    let ok = gs.iter().all(|g| {
        let (Some(&first), n) = (g.first(), g.len()) else { return true };
        usize::try_from(first).ok().and_then(|f| shape.get(f..f + n)).is_some_and(|s| dynamic(s) < 2)
    });
    ok.then(|| alloc::vec![Folded::Value(inner_src)])
}

impl<'a> Fold<'a> for tensor::ExpandShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let inv = ssa.value(self.src).defining_op().and_then(|d| ssa.op(d).get::<tensor::CollapseShapeOp>());
        fold_reshape(ssa, self.src, self.result, self.reassociation, c, inv.as_ref().map(|i| (i.src, i.reassociation, i.result)))
    }
}

impl<'a> Fold<'a> for tensor::CollapseShapeOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let inv = ssa.value(self.src).defining_op().and_then(|d| ssa.op(d).get::<tensor::ExpandShapeOp>());
        fold_reshape(ssa, self.src, self.result, self.reassociation, c, inv.as_ref().map(|i| (i.src, i.reassociation, i.result)))
    }
}

/// 静态形状、类型不变、没有 `nofold`：就是源
impl<'a> Fold<'a> for tensor::PadOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        (ctx.element_count(self.result).is_some() && ssa.value(self.source).ty() == self.result && !self.nofold).then(|| alloc::vec![Folded::Value(self.source)])
    }
}
