//! memref 方言的折叠（MLIR `MemRefOps.cpp` 各 op 的 `fold`）。折出的常量用 `arith.constant` 物化（memref 方言的
//! `materializeConstant`）。
//!
//! 没做的部分：`load` 读 splat 常量全局（要查模块的符号表，拆分任务里看不到）、`extract_strided_metadata` 把静态的
//! 偏移 / 大小 / 步长结果换成常量（替换部分结果的用处，不是 fold 能表达的）、`transpose` 合并两个置换、
//! `expand_shape` / `collapse_shape`（转 llvm 前已展开）、`dma_*`。

use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Dim, IntoStatic, OpId, ShapedKind, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, memref};

use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<memref::AssumeAlignmentOp>()
        .add::<memref::CastOp>()
        .add::<memref::CopyOp>()
        .add::<memref::DeallocOp>()
        .add::<memref::DimOp>()
        .add::<memref::ExtractStridedMetadataOp>()
        .add::<memref::LoadOp>()
        .add::<memref::MemorySpaceCastOp>()
        .add::<memref::PrefetchOp>()
        .add::<memref::RankOp>()
        .add::<memref::ReinterpretCastOp>()
        .add::<memref::StoreOp>()
        .add::<memref::TransposeOp>()
        .add::<memref::ViewOp>()
        .add::<memref::AtomicRMWOp>();
    t.materialize_with::<arith::Constant>("memref");
}

/// 第 `i` 个操作数是标量整数常量时的值
fn int_at(c: &[Option<&Attribute<'_>>], i: usize) -> Option<i64> {
    let k = Const::try_from((*c.get(i)?)?).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

fn index_attr(n: i64) -> Folded {
    Folded::Attr(Const::int(ApInt::new(64, i128::from(n)), Type::Index).into())
}

/// 有秩 memref 类型
fn ranked(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some())
}

/// MLIR `foldMemRefCast`：`v` 由 `memref.cast` 得来、且 cast 的源不是无秩 memref 时，cast 的源
fn cast_source(ssa: &SsaCfg<'_>, v: ValueId) -> Option<ValueId> {
    let c = ssa.get::<memref::CastOp>(ssa.defining_op(v)?)?;
    ranked(ssa.value_type(c.source)).then_some(c.source)
}

/// MLIR `getStridesAndOffset`：恒等布局按行主序（某维之后有动态大小则步长动态），strided 布局取其值；其它仿射布局为 `None`
fn strides_and_offset(ty: &Type<'_>) -> Option<(Vec<i64>, i64)> {
    let Type::Shaped(s) = ty else { return None };
    let shape = s.shape.as_ref()?;
    match s.layout() {
        Some(l) if !l.is_identity_map() => {
            let sl = s.strided()?;
            Some((sl.strides, sl.offset))
        }
        _ => {
            let mut strides = alloc::vec![0; shape.len()];
            let mut acc = Some(1i64);
            for i in (0..shape.len()).rev() {
                strides[i] = acc.unwrap_or(Dim::DYNAMIC);
                acc = match (acc, &shape[i]) {
                    (Some(a), Dim::Static(n)) => a.checked_mul(*n),
                    _ => None,
                };
            }
            Some((strides, 0))
        }
    }
}

/// MLIR `CastOp::canFoldIntoConsumerOp`：有秩之间、元素与秩相同、都是 strided 形式，且 cast 不让大小 / 偏移 / 步长更静态
fn cast_foldable_into_consumer(ssa: &SsaCfg<'_>, v: ValueId) -> Option<ValueId> {
    let c = ssa.get::<memref::CastOp>(ssa.defining_op(v)?)?;
    let (src, dst) = (ssa.value_type(c.source), ssa.value_type(v));
    if !ranked(src) || !ranked(dst) || src.element_type() != dst.element_type() {
        return None;
    }
    let (ss, ds) = (src.dims()?, dst.dims()?);
    if ss.len() != ds.len() {
        return None;
    }
    let ((s_strides, s_off), (d_strides, d_off)) = (strides_and_offset(src)?, strides_and_offset(dst)?);
    let more_static = |s: i64, d: i64| s != d && s == Dim::DYNAMIC && d != Dim::DYNAMIC;
    if ss.iter().zip(&ds).any(|(&s, &d)| more_static(s, d)) || more_static(s_off, d_off) || s_strides.iter().zip(&d_strides).any(|(&s, &d)| more_static(s, d)) {
        return None;
    }
    Some(c.source)
}

impl<'a> Fold<'a> for memref::AssumeAlignmentOp {
    /// `assume_alignment(assume_alignment(x, a), a)` → 内层的结果
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let inner = ssa.get::<memref::AssumeAlignmentOp>(ssa.defining_op(self.memref)?)?;
        (inner.alignment == self.alignment).then(|| alloc::vec![Folded::Value(self.memref)])
    }
}

impl<'a> Fold<'a> for memref::CastOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `cast(cast(x))` → `cast(x)`（内层的源不是无秩时）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let source = cast_source(ssa, self.source)?;
        Some(Self { source, dest: ssa.value_type(ssa.result(op, 0)).clone().into_static(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::CopyOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `copy(cast(x), y)` → `copy(x, y)`（先看源，再看目标，只换一个）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        if let Some(source) = cast_foldable_into_consumer(ssa, self.source) {
            return Some(Self { source, ..self.clone() });
        }
        let target = cast_foldable_into_consumer(ssa, self.target)?;
        Some(Self { target, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::DeallocOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `dealloc(cast(x))` → `dealloc(x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        Some(Self { memref: cast_source(ssa, self.memref)?, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::DimOp {
    /// 下标为常量时：静态维 → 常量；动态维取 `alloc` / `alloca` / `view` / `subview` 给的动态大小
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let index = int_at(c, 1)?;
        let ty = ssa.value_type(self.source);
        if !ranked(ty) {
            return None;
        }
        let shape = ty.shape()?;
        let i = usize::try_from(index).ok().filter(|&i| i < shape.len())?;
        if let Dim::Static(n) = shape[i] {
            return Some(alloc::vec![index_attr(n)]);
        }
        let k = shape[..i].iter().filter(|d| !matches!(d, Dim::Static(_))).count();
        let def = ssa.defining_op(self.source)?;
        let size = if let Some(a) = ssa.get::<memref::AllocOp>(def) {
            *a.dynamic_sizes.get(k)?
        } else if let Some(a) = ssa.get::<memref::AllocaOp>(def) {
            *a.dynamic_sizes.get(k)?
        } else if let Some(v) = ssa.get::<memref::ViewOp>(def) {
            *v.sizes.get(k)?
        } else if let Some(s) = ssa.get::<memref::SubViewOp>(def) {
            // 动态的源大小依次对应结果的动态维（丢掉的维大小都是静态 1）
            let n = s.static_sizes.dense_values()?.iter().filter(|&&x| x == Dim::DYNAMIC).count();
            if k >= n {
                return None;
            }
            *s.sizes.get(k)?
        } else {
            return None;
        };
        Some(alloc::vec![Folded::Value(size)])
    }

    /// `dim(cast(x))` → `dim(x)`：同 MLIR，只在下标为常量、源有秩时
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let index = int_at(c, 1)?;
        let rank = ssa.value_type(self.source).shape().filter(|_| ranked(ssa.value_type(self.source)))?.len();
        usize::try_from(index).ok().filter(|&i| i < rank)?;
        let source = cast_source(ssa, self.source)?;
        Some(Self { source, result: Type::Index, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::ExtractStridedMetadataOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `extract_strided_metadata(cast(x))` → `extract_strided_metadata(x)`（`x` 有秩时）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let c = ssa.get::<memref::CastOp>(ssa.defining_op(self.source)?)?;
        ranked(ssa.value_type(c.source)).then(|| Self { source: c.source, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::LoadOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `load(cast(x))` → `load(x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, result: ssa.value_type(ssa.result(op, 0)).clone().into_static(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::MemorySpaceCastOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `memory_space_cast(memory_space_cast(v))` → `memory_space_cast(v)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let parent = ssa.get::<memref::MemorySpaceCastOp>(ssa.defining_op(self.source)?)?;
        Some(Self { source: parent.source, dest: ssa.value_type(ssa.result(op, 0)).clone().into_static(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::PrefetchOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `prefetch(cast(x))` → `prefetch(x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::RankOp {
    /// 有秩 → 秩的常量
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let n = ssa.value_type(self.memref).shape()?.len();
        Some(alloc::vec![index_attr(n as i64)])
    }
}

impl<'a> Fold<'a> for memref::ReinterpretCastOp {
    /// 偏移为 0、静态形状、类型不变 → 源
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        if self.prev_source(ssa).is_some() {
            return None;
        }
        let res = ssa.value_type(ssa.result(op, 0));
        let static_shape = res.shape()?.iter().all(|d| matches!(d, Dim::Static(_)));
        let zero_offset = self.static_offsets.dense_values()?.first() == Some(&0);
        (static_shape && ssa.value_type(self.source) == res && zero_offset).then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// `reinterpret_cast(reinterpret_cast(x))` / `reinterpret_cast(cast(x))` / `reinterpret_cast(偏移全 0 的 subview(x))`
    /// → `reinterpret_cast(x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let source = self.prev_source(ssa)?;
        Some(Self { source, result: ssa.value_type(ssa.result(op, 0)).clone().into_static(), ..self.clone() })
    }
}

trait PrevSource {
    fn prev_source(&self, ssa: &SsaCfg<'_>) -> Option<ValueId>;
}

impl PrevSource for memref::ReinterpretCastOp {
    fn prev_source(&self, ssa: &SsaCfg<'_>) -> Option<ValueId> {
        let def = ssa.defining_op(self.source)?;
        if let Some(p) = ssa.get::<memref::ReinterpretCastOp>(def) {
            return Some(p.source);
        }
        if let Some(p) = ssa.get::<memref::CastOp>(def) {
            return Some(p.source);
        }
        let s = ssa.get::<memref::SubViewOp>(def)?;
        let zero_static = s.static_offsets.dense_values()?.iter().all(|&o| o == 0);
        (zero_static && s.offsets.is_empty()).then_some(s.source)
    }
}

impl<'a> Fold<'a> for memref::StoreOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `store(v, cast(x))` → `store(v, x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::TransposeOp {
    /// 恒等置换且类型不变 → 输入
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let map = mlircontext::AffineMap::try_from(&self.permutation).ok()?;
        (map.is_identity() && ssa.value_type(self.in_) == ssa.value_type(ssa.result(op, 0))).then(|| alloc::vec![Folded::Value(self.in_)])
    }
}

impl<'a> Fold<'a> for memref::ViewOp {
    /// 类型不变、静态形状、字节偏移为常量 0 → 源
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let res = ssa.value_type(ssa.result(op, 0));
        let static_shape = res.shape()?.iter().all(|d| matches!(d, Dim::Static(_)));
        (static_shape && ssa.value_type(self.source) == res && int_at(c, 1) == Some(0)).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

impl<'a> Fold<'a> for memref::AtomicRMWOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// `atomic_rmw(v, cast(x))` → `atomic_rmw(v, x)`
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, result: ssa.value_type(ssa.result(op, 0)).clone().into_static(), ..self.clone() })
    }
}
