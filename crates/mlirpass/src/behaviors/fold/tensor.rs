//! tensor 方言的折叠（MLIR `TensorOps.cpp`）。折出的常量用 `arith.constant` 物化，complex 标量用 `complex.constant`（tensor 方言的 `materializeConstant`）

use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Dim, IntoStatic, OpId, Scalar, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, complex, tensor};

use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<tensor::DimOp>()
        .add::<tensor::BitcastOp>()
        .add::<tensor::CastOp>()
        .add::<tensor::CollapseShapeOp>()
        .add::<tensor::ConcatOp>()
        .add::<tensor::ExpandShapeOp>()
        .add::<tensor::ExtractOp>()
        .add::<tensor::ExtractSliceOp>()
        .add::<tensor::InsertSliceOp>()
        .add::<tensor::PadOp>()
        .add::<tensor::FromElementsOp>()
        .add::<tensor::GatherOp>()
        .add::<tensor::InsertOp>()
        .add::<tensor::RankOp>()
        .add::<tensor::ReshapeOp>()
        .add::<tensor::SplatOp>();
    // `TensorDialect::materializeConstant`：先 `arith.constant`，再 `complex.constant`
    t.materialize_with::<arith::Constant>("tensor");
    t.materialize_with::<complex::ConstantOp>("tensor");
}

/// 第 `i` 个操作数是标量整数常量时的值
fn int_at(c: &[Option<Attribute<'static>>], i: usize) -> Option<i64> {
    let k = Const::try_from(c.get(i)?.as_ref()?).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

impl<'a> Fold<'a> for tensor::DimOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let index = int_at(c, 1)?;
        let shape = ssa.value_type(self.source).shape()?;
        let i = usize::try_from(index).ok().filter(|&i| i < shape.len())?;
        // 静态维
        if let Dim::Static(n) = shape[i] {
            return Some(alloc::vec![Folded::Attr(Const::int(ApInt::new(64, i128::from(n)), Type::Index).into())]);
        }
        let def = ssa.defining_op(self.source)?;
        // tensor.generate 的动态大小
        if let Some(g) = ssa.get::<tensor::GenerateOp>(def) {
            let k = shape[..i].iter().filter(|d| matches!(d, Dim::Dynamic)).count();
            return Some(alloc::vec![Folded::Value(*g.dynamic_extents.get(k)?)]);
        }
        // 不降秩的 tensor.extract_slice 的动态大小
        if let Some(s) = ssa.get::<tensor::ExtractSliceOp>(def) {
            let src_rank = ssa.value_type(s.source).shape()?.len();
            let sizes = s.static_sizes.dense_values()?;
            if s.result.shape()?.len() == src_rank && sizes.get(i) == Some(&i64::MIN) {
                let k = sizes[..i].iter().filter(|&&x| x == i64::MIN).count();
                return Some(alloc::vec![Folded::Value(*s.sizes.get(k)?)]);
            }
        }
        None
    }

    /// `dim(cast(x))` → `dim(x)`：cast 的源不比结果少静态信息时（MLIR 的 `foldTensorCast`）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Self> {
        let source = foldable_cast_source(ssa, self.source)?;
        Some(Self { source, ..self.clone() })
    }
}

/// `v` 由 `tensor.cast` 得来、且 cast 的源至少和结果一样静态时，cast 的源（MLIR 的 `canFoldIntoConsumerOp`）
fn foldable_cast_source(ssa: &SsaCfg<'_>, v: ValueId) -> Option<ValueId> {
    let c = ssa.get::<tensor::CastOp>(ssa.defining_op(v)?)?;
    let (dest, src) = (ssa.value_type(v).dims()?, ssa.value_type(c.source).dims()?);
    let elem_ok = ssa.value_type(v).element_type() == ssa.value_type(c.source).element_type();
    let more_static = dest.len() == src.len() && dest.iter().zip(&src).all(|(&d, &s)| d == Dim::DYNAMIC || s != Dim::DYNAMIC);
    (elem_ok && more_static).then_some(c.source)
}

/// 张量常量（splat 或逐元素）
fn elements(c: &[Option<Attribute<'static>>], i: usize) -> Option<Const<'static>> {
    Const::elements_attr(c.get(i)?.as_ref()?)
}

/// 标量常量 `v`、元素类型 `ty`
fn scalar_attr(v: Scalar, ty: &Type<'_>) -> Folded {
    Folded::Attr(Const::scalar(v, ty.clone().into_static()).into())
}

/// `v` 由 `arith.constant` 定义时的整数值
fn defined_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let k = Const::try_from(&ssa.get::<arith::Constant>(ssa.defining_op(v)?)?.value).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

/// 两个下标相同：同一个值，或同一个整数常量（MLIR 比较 `getAsOpFoldResult`）
fn same_index(ssa: &SsaCfg<'_>, a: ValueId, b: ValueId) -> bool {
    a == b || matches!((defined_int(ssa, a), defined_int(ssa, b)), (Some(x), Some(y)) if x == y)
}

impl<'a> Fold<'a> for tensor::ExtractOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let tensor_ty = ssa.value_type(self.tensor);
        let elem = tensor_ty.element_type();
        let konst = elements(c, 0);
        // splat 常量：直接是那个值
        if let Some(k) = &konst
            && k.values.len() == 1
        {
            return Some(alloc::vec![scalar_attr(k.values[0], elem)]);
        }
        let indices: Option<Vec<i64>> = (1..=self.indices.len()).map(|i| int_at(c, i)).collect();
        if let Some(indices) = indices {
            let dims = tensor_ty.dims()?;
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
            if let Some(f) = ssa.defining_op(self.tensor).and_then(|d| ssa.get::<tensor::FromElementsOp>(d)) {
                return Some(alloc::vec![Folded::Value(f.elements[flat(f.elements.len())?])]);
            }
            // 逐元素常量：取那一个（下标都在界内）
            if let Some(k) = &konst {
                let valid = indices.len() == dims.len() && indices.iter().zip(&dims).all(|(&i, &d)| i >= 0 && i < d);
                if valid {
                    return Some(alloc::vec![scalar_attr(k.at(flat(usize::MAX)?), elem)]);
                }
            }
        }
        // extract(insert(%s, %t[idx]), [idx]) → %s
        let ins = ssa.get::<tensor::InsertOp>(ssa.defining_op(self.tensor)?)?;
        let same = *ssa.value_type(ins.scalar) == self.result && ins.indices.len() == self.indices.len() && ins.indices.iter().zip(&self.indices).all(|(&a, &b)| same_index(ssa, a, b));
        same.then(|| alloc::vec![Folded::Value(ins.scalar)])
    }
}

/// 元素全是常量时折成张量常量（元素类型是整数、index、浮点或复数时）
impl<'a> Fold<'a> for tensor::FromElementsOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let elem = self.result.element_type();
        if !matches!(elem, Type::Integer { .. } | Type::Index | Type::Float(_) | Type::Complex(_)) {
            return None;
        }
        let values: Option<Vec<Scalar>> = c
            .iter()
            .map(|a| {
                let k = Const::try_from(a.as_ref()?).ok()?;
                if k.elements {
                    return None;
                }
                k.values.first().copied()
            })
            .collect();
        let k = Const {
            ty: self.result.clone(),
            values: values?,
            elements: true,
        };
        Some(alloc::vec![Folded::Attr(k.into())])
    }
}

/// 往 splat 常量里插入同一个值：还是它
impl<'a> Fold<'a> for tensor::InsertOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let scalar = Const::try_from(c.first()?.as_ref()?).ok().filter(|k| !k.elements)?;
        let dest = elements(c, 1).filter(|k| k.values.len() == 1)?;
        let a = c.get(1)?.clone()?;
        (scalar.values.first() == dest.values.first()).then(|| alloc::vec![Folded::Attr(a)])
    }
}

/// 有秩时折成秩
impl<'a> Fold<'a> for tensor::RankOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let n = ssa.value_type(self.tensor).shape()?.len();
        Some(alloc::vec![Folded::Attr(Const::int(ApInt::new(64, n as i128), Type::Index).into())])
    }
}

/// splat 常量换成静态的结果类型（MLIR 的 `reshapeConstantSource`）
fn reshape_splat(c: &[Option<Attribute<'static>>], ty: &Type<'static>) -> Option<Folded> {
    let k = elements(c, 0).filter(|k| k.values.len() == 1)?;
    ty.element_count()?;
    Some(Folded::Attr(Const::splat(k.values[0], ty.clone()).into()))
}

impl<'a> Fold<'a> for tensor::ReshapeOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if let Some(f) = reshape_splat(c, &self.result) {
            return Some(alloc::vec![f]);
        }
        let source_ty = ssa.value_type(self.source);
        if ssa.defining_op(self.source).is_some_and(|d| ssa.is::<tensor::ReshapeOp>(d)) || *source_ty != self.result {
            return None;
        }
        let dims = source_ty.dims()?;
        // 0 维、1 维且类型相同：什么也没做
        if dims.len() <= 1 {
            return Some(alloc::vec![Folded::Value(self.source)]);
        }
        // 形状来自 from_elements，逐维是同样的静态大小或 `tensor.dim %source, i`
        let f = ssa.get::<tensor::FromElementsOp>(ssa.defining_op(self.shape)?)?;
        let noop = f.elements.len() == dims.len()
            && f.elements.iter().enumerate().all(|(i, &e)| {
                if let Some(k) = defined_int(ssa, e) {
                    return k == dims[i];
                }
                ssa.defining_op(e)
                    .and_then(|d| ssa.get::<tensor::DimOp>(d))
                    .is_some_and(|d| d.source == self.source && defined_int(ssa, d.index) == Some(i as i64))
            });
        noop.then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// 源也是 `tensor.reshape` 时直接用它的源
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Self> {
        let inner = ssa.get::<tensor::ReshapeOp>(ssa.defining_op(self.source)?)?;
        Some(Self { source: inner.source, ..self.clone() })
    }
}

/// 常量标量、静态形状：折成 splat 常量
impl<'a> Fold<'a> for tensor::SplatOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let k = Const::try_from(c.first()?.as_ref()?).ok().filter(|k| !k.elements)?;
        if !matches!(k.ty, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return None;
        }
        self.aggregate.element_count()?;
        Some(alloc::vec![Folded::Attr(Const::splat(*k.values.first()?, self.aggregate.clone()).into())])
    }
}

/// 源与结果类型相同的 cast 折成源（MLIR 里 `CastOpInterface` 的通用折叠 `foldCastInterfaceOp`）
impl<'a> Fold<'a> for tensor::CastOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        (*ssa.value_type(self.source) == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

/// 只有一个输入、类型与结果相同：就是它
impl<'a> Fold<'a> for tensor::ConcatOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        match *self.inputs {
            [x] if *ssa.value_type(x) == self.result => Some(alloc::vec![Folded::Value(x)]),
            _ => None,
        }
    }
}

/// 一列切片参数的常量值：静态的直接取，动态的看第 `first` 个起的操作数是不是常量
fn mixed_ints(stat: &Attribute<'_>, first: usize, c: &[Option<Attribute<'static>>]) -> Vec<Option<i64>> {
    let mut k = first;
    stat.dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|x| {
            if x == i64::MIN {
                k += 1;
                int_at(c, k - 1)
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
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        if let Some(f) = reshape_splat(c, &self.result) {
            return Some(alloc::vec![f]);
        }
        let source_ty = ssa.value_type(self.source);
        let (no, ns) = (self.offsets.len(), self.sizes.len());
        if *source_ty == self.result {
            let offsets = mixed_ints(&self.static_offsets, 1, c);
            let sizes = mixed_ints(&self.static_sizes, 1 + no, c);
            let strides = mixed_ints(&self.static_strides, 1 + no + ns, c);
            if identity_slice(&offsets, &sizes, &strides, &source_ty.dims()?) {
                return Some(alloc::vec![Folded::Value(self.source)]);
            }
        }
        // extract_slice(insert_slice(%s, ..), 同样的切片) → %s
        let ins = ssa.get::<tensor::InsertSliceOp>(ssa.defining_op(self.source)?)?;
        let same = *ssa.value_type(ins.source) == self.result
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
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let source_ty = ssa.value_type(self.source);
        let (no, ns) = (self.offsets.len(), self.sizes.len());
        let sizes = mixed_ints(&self.static_sizes, 2 + no, c);
        if *source_ty == self.result && source_ty.element_count().is_some() {
            let offsets = mixed_ints(&self.static_offsets, 2, c);
            let strides = mixed_ints(&self.static_strides, 2 + no + ns, c);
            if identity_slice(&offsets, &sizes, &strides, &source_ty.dims()?) {
                return Some(alloc::vec![Folded::Value(self.source)]);
            }
        }
        // insert_slice(extract_slice(%d, 切片), %d, 同样的切片) → %d
        if let Some(e) = ssa.defining_op(self.source).and_then(|d| ssa.get::<tensor::ExtractSliceOp>(d))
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
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Self> {
        let prev = ssa.get::<tensor::InsertSliceOp>(ssa.defining_op(self.dest)?)?;
        let ok = ssa.value_type(prev.source) == ssa.value_type(self.source)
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
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        (*ssa.value_type(self.source) == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

/// 从 splat 常量里 gather：结果类型的 splat
impl<'a> Fold<'a> for tensor::GatherOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![reshape_splat(c, &self.result)?])
    }
}

/// 重排的维分组
fn groups(a: &Attribute<'_>) -> Option<Vec<Vec<i64>>> {
    let Attribute::Array(gs) = a else { return None };
    gs.iter().map(Attribute::int_values).collect()
}

/// expand / collapse 共用的折叠（MLIR 的 `foldReshapeOp`）：类型不变 → 源；静态结果的张量常量 → 换形状；
/// 紧跟在反向重排之后、能抵消 → 最初的源。`inverse`：源由反向重排得来时的 (它的源, 它的分组属性, 它的结果类型)
fn fold_reshape(
    ssa: &SsaCfg<'_>,
    src: ValueId,
    result: &Type<'static>,
    reassociation: &Attribute<'_>,
    c: &[Option<Attribute<'static>>],
    inverse: Option<(ValueId, &Attribute<'_>, &Type<'_>)>,
) -> Option<Vec<Folded>> {
    if ssa.value_type(src) == result {
        return Some(alloc::vec![Folded::Value(src)]);
    }
    if let Some(k) = elements(c, 0)
        && result.element_count().is_some()
    {
        return Some(alloc::vec![Folded::Attr(Const { ty: result.clone(), ..k }.into())]);
    }
    let (inner_src, inner_reassoc, inner_result) = inverse?;
    let src_ty = ssa.value_type(inner_src);
    if src_ty != result {
        return None;
    }
    let shape = src_ty.dims()?;
    let dynamic = |s: &[i64]| s.iter().filter(|&&d| d == Dim::DYNAMIC).count();
    if dynamic(&shape) < 2 {
        return Some(alloc::vec![Folded::Value(inner_src)]);
    }
    let gs = groups(reassociation)?;
    if groups(inner_reassoc)? != gs {
        return None;
    }
    if shape.len() < inner_result.dims()?.len() {
        return Some(alloc::vec![Folded::Value(inner_src)]);
    }
    let ok = gs.iter().all(|g| {
        let (Some(&first), n) = (g.first(), g.len()) else { return true };
        usize::try_from(first).ok().and_then(|f| shape.get(f..f + n)).is_some_and(|s| dynamic(s) < 2)
    });
    ok.then(|| alloc::vec![Folded::Value(inner_src)])
}

impl<'a> Fold<'a> for tensor::ExpandShapeOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let inv = ssa.defining_op(self.src).and_then(|d| ssa.get::<tensor::CollapseShapeOp>(d));
        fold_reshape(ssa, self.src, &self.result, &self.reassociation, c, inv.as_ref().map(|i| (i.src, &i.reassociation, &i.result)))
    }
}

impl<'a> Fold<'a> for tensor::CollapseShapeOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let inv = ssa.defining_op(self.src).and_then(|d| ssa.get::<tensor::ExpandShapeOp>(d));
        fold_reshape(ssa, self.src, &self.result, &self.reassociation, c, inv.as_ref().map(|i| (i.src, &i.reassociation, &i.result)))
    }
}

/// 静态形状、类型不变、没有 `nofold`：就是源
impl<'a> Fold<'a> for tensor::PadOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        (self.result.element_count().is_some() && *ssa.value_type(self.source) == self.result && !self.nofold).then(|| alloc::vec![Folded::Value(self.source)])
    }
}
