//! memref 方言的折叠（MLIR `MemRefOps.cpp` 各 op 的 `fold`）。折出的常量用 `arith.constant` 物化（memref 方言的
//! `materializeConstant`）。
//!
//! 没做的部分：`load` 读 splat 常量全局（要查模块的符号表，拆分任务里看不到）、`extract_strided_metadata` 把静态的
//! 偏移 / 大小 / 步长结果换成常量（替换部分结果的用处，不是 fold 能表达的）、`transpose` 合并两个置换、
//! `expand_shape` / `collapse_shape` 折常量（memref 没有常量）、`dma_*`。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, ValueId, AttrTrait, Context};
use mlirformat::{ApInt, Const, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::memref;

use super::arith::konst;
use super::{Fold, Folded};

fn index_attr(ctx: &Context, n: i64) -> Folded {
    Folded::Attr(Const::int(ApInt::new(64, i128::from(n)), Ty::INDEX).into_attr(ctx))
}

/// 有秩 memref 类型
fn ranked(ctx: &Context, ty: Ty) -> bool {
    Shaped::memref(ty, ctx).is_some_and(|m| m.rank().is_some())
}

/// MLIR `foldMemRefCast`：`v` 由 `memref.cast` 得来、且 cast 的源不是无秩 memref 时，cast 的源
pub(super) fn cast_source(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    let ctx = ssa.ctx();
    let c = ssa.op(ssa.value(v).defining_op()?).get::<memref::CastOp>()?;
    ranked(ctx, ssa.value(c.source).ty()).then_some(c.source)
}

/// MLIR `getStridesAndOffset`（见 `MemRefType::strides_and_offset`）
pub(crate) fn strides_and_offset(ctx: &Context, ty: Ty) -> Option<(Vec<i64>, i64)> {
    Shaped::memref(ty, ctx)?.strides_and_offset(ctx)
}

/// MLIR `CastOp::canFoldIntoConsumerOp`：有秩之间、元素与秩相同、都是 strided 形式，且 cast 不让大小 / 偏移 / 步长更静态
pub(crate) fn cast_foldable_into_consumer(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    let ctx = ssa.ctx();
    let c = ssa.op(ssa.value(v).defining_op()?).get::<memref::CastOp>()?;
    let (src, dst) = (ssa.value(c.source).ty(), ssa.value(v).ty());
    if !ranked(ctx, src) || !ranked(ctx, dst) || ctx.elem(src) != ctx.elem(dst) {
        return None;
    }
    let (ss, ds) = (Shaped::dims_of(src, ctx)?, Shaped::dims_of(dst, ctx)?);
    if ss.len() != ds.len() {
        return None;
    }
    let ((s_strides, s_off), (d_strides, d_off)) = (strides_and_offset(ctx, src)?, strides_and_offset(ctx, dst)?);
    let more_static = |s: i64, d: i64| s != d && s == Shaped::DYNAMIC && d != Shaped::DYNAMIC;
    if ss.iter().zip(&ds).any(|(&s, &d)| more_static(s, d)) || more_static(s_off, d_off) || s_strides.iter().zip(&d_strides).any(|(&s, &d)| more_static(s, d)) {
        return None;
    }
    Some(c.source)
}

/// 上游 `memref::foldMemRefCast`：操作数是源不为无秩的 `memref.cast` 时换成源
pub(crate) struct MemRefCastFold<'r, 'a> {
    pub(crate) ssa: &'r StaticSingleAssignment<'a>,
}

impl MemRefCastFold<'_, '_> {
    /// `v` 是可并的 `memref.cast` 时它的源
    pub(crate) fn source(&self, v: ValueId) -> Option<ValueId> {
        let ctx = self.ssa.ctx();
        let c = self.ssa.op(self.ssa.value(v).defining_op()?).get::<memref::CastOp>()?;
        Shaped::memref(self.ssa.value(c.source).ty(), ctx).is_some_and(|m| m.rank().is_some()).then_some(c.source)
    }
}

impl<'a> Fold<'a> for memref::AssumeAlignmentOp {
    /// `assume_alignment(assume_alignment(x, a), a)` → 内层的结果
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let inner = ssa.op(ssa.value(self.memref).defining_op()?).get::<memref::AssumeAlignmentOp>()?;
        (inner.alignment == self.alignment).then(|| alloc::vec![Folded::Value(self.memref)])
    }
}

impl<'a> Fold<'a> for memref::CastOp {
    /// 源与目的类型相同（上游 `CastOpInterface` 的恒等折叠）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.source).ty() == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// `cast(cast(x))` → `cast(x)`（内层的源不是无秩时）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let source = cast_source(ssa, self.source)?;
        Some(Self { source, dest: ssa.value(ssa.op(op).results()[0]).ty(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::CopyOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `copy(cast(x), y)` → `copy(x, y)`（先看源，再看目标，只换一个）
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        if let Some(source) = cast_foldable_into_consumer(ssa, self.source) {
            return Some(Self { source, ..self.clone() });
        }
        let target = cast_foldable_into_consumer(ssa, self.target)?;
        Some(Self { target, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::DeallocOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `dealloc(cast(x))` → `dealloc(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        Some(Self { memref: cast_source(ssa, self.memref)?, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::DimOp {
    /// 下标为常量时：静态维 → 常量；动态维取 `alloc` / `alloca` / `view` / `subview` 给的动态大小
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let index = konst(ctx, c, 1).and_then(|x| x.scalar_i64())?;
        let ty = ssa.value(self.source).ty();
        if !ranked(ctx, ty) {
            return None;
        }
        let shape = Shaped::of(ty, ctx).and_then(|s| s.shape)?;
        let i = usize::try_from(index).ok().filter(|&i| i < shape.len())?;
        if let Dim::Static(n) = shape[i] {
            return Some(alloc::vec![index_attr(ctx, n)]);
        }
        let k = shape[..i].iter().filter(|d| !matches!(d, Dim::Static(_))).count();
        let def = ssa.value(self.source).defining_op()?;
        let size = if let Some(a) = ssa.op(def).get::<memref::AllocOp>() {
            *a.dynamic_sizes.get(k)?
        } else if let Some(a) = ssa.op(def).get::<memref::AllocaOp>() {
            *a.dynamic_sizes.get(k)?
        } else if let Some(v) = ssa.op(def).get::<memref::ViewOp>() {
            *v.sizes.get(k)?
        } else if let Some(s) = ssa.op(def).get::<memref::SubViewOp>() {
            // 动态的源大小依次对应结果的动态维（丢掉的维大小都是静态 1）
            let n = Const::ints_of(ctx, s.static_sizes)?.iter().filter(|&&x| x == Shaped::DYNAMIC).count();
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
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let index = konst(ctx, c, 1).and_then(|x| x.scalar_i64())?;
        let rank = Shaped::of(ssa.value(self.source).ty(), ctx).and_then(|s| s.shape).filter(|_| ranked(ctx, ssa.value(self.source).ty()))?.len();
        usize::try_from(index).ok().filter(|&i| i < rank)?;
        let source = cast_source(ssa, self.source)?;
        Some(Self { source, result: mlircontext::Ty::INDEX, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::ExtractStridedMetadataOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `extract_strided_metadata(cast(x))` → `extract_strided_metadata(x)`（`x` 有秩时）。上游同一个 fold 里先把
    /// 源类型里静态的偏移 / 大小 / 步长结果换成常量（这里由规范化规则做）：还有这样的用处时先不吞 cast，免得丢了静态信息
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let c = ssa.op(ssa.value(self.source).defining_op()?).get::<memref::CastOp>()?;
        let ty = ssa.value(self.source).ty();
        let rank = self.sizes.len();
        let shape: Vec<i64> = Shaped::of(ty, ctx).and_then(|s| s.shape)?.iter().map(|d| if let Dim::Static(n) = d { n } else { &Shaped::DYNAMIC }).copied().collect();
        let (strides, offset) = strides_and_offset(ctx, ty)?;
        let statics: Vec<i64> = core::iter::once(offset).chain(shape).chain(strides).collect();
        let results = ssa.op(op).results();
        if results[1..].iter().zip(&statics).take(1 + 2 * rank).any(|(&v, &s)| s != Shaped::DYNAMIC && ssa.value(v).has_uses()) {
            return None;
        }
        ranked(ctx, ssa.value(c.source).ty()).then(|| Self { source: c.source, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::ExpandShapeOp {
    /// MLIR `foldReshapeOp`：类型不变 → 源；`expand(collapse(x))` 且结果类型同 `x` → `x`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let res = ssa.value(ssa.op(op).results()[0]).ty();
        if ssa.value(self.src).ty() == res {
            return Some(alloc::vec![Folded::Value(self.src)]);
        }
        let inv = ssa.op(ssa.value(self.src).defining_op()?).get::<memref::CollapseShapeOp>()?;
        (ssa.value(inv.src).ty() == res).then(|| alloc::vec![Folded::Value(inv.src)])
    }
}

impl<'a> Fold<'a> for memref::CollapseShapeOp {
    /// MLIR `foldReshapeOp`：类型不变 → 源；`collapse(expand(x))` 且结果类型同 `x` → `x`
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let res = ssa.value(ssa.op(op).results()[0]).ty();
        if ssa.value(self.src).ty() == res {
            return Some(alloc::vec![Folded::Value(self.src)]);
        }
        let inv = ssa.op(ssa.value(self.src).defining_op()?).get::<memref::ExpandShapeOp>()?;
        (ssa.value(inv.src).ty() == res).then(|| alloc::vec![Folded::Value(inv.src)])
    }
}

/// 静态 / 动态混写的一维（`static_sizes` 里 `Dim::DYNAMIC` 处依次取动态值），比较同 MLIR 的 `OpFoldResult`：
/// 静态比数，动态比是不是同一个值
#[derive(PartialEq, Eq)]
enum Mixed {
    Static(i64),
    Value(ValueId)}

fn mixed(ctx: &Context, statics: Attr, dynamic: &[ValueId]) -> Option<Vec<Mixed>> {
    let mut it = dynamic.iter();
    Const::ints_of(ctx, statics)?.into_iter().map(|s| if s == Shaped::DYNAMIC { it.next().map(|&v| Mixed::Value(v)) } else { Some(Mixed::Static(s)) }).collect()
}

impl<'a> Fold<'a> for memref::SubViewOp {
    /// 类型不变、静态形状、布局不是动态的 strided → 源；`subview(subview(x))` 外层偏移全 0、步长全 1、大小同内层、
    /// 类型不变 → 内层
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let res = ssa.value(ssa.op(op).results()[0]).ty();
        let same = ssa.value(self.source).ty() == res;
        let Some(s) = Shaped::of(res, ctx) else { return None };
        let static_shape = s.shape.as_ref()?.iter().all(|d| matches!(d, Dim::Static(_)));
        let static_layout = s.strided(ctx).is_none_or(|l| l.offset != Shaped::DYNAMIC && l.strides.iter().all(|&x| x != Shaped::DYNAMIC));
        if same && static_shape && static_layout {
            return Some(alloc::vec![Folded::Value(self.source)]);
        }
        let inner = ssa.op(ssa.value(self.source).defining_op()?).get::<memref::SubViewOp>()?;
        // 动态的偏移 / 步长按常量操作数认（同 MLIR `isZeroInteger` / `isOneInteger`）；操作数次序：源、偏移、大小、步长
        let all = |statics: Attr, first: usize, want: i64| -> Option<bool> {
            let mut k = first;
            Some(Const::ints_of(ctx, statics)?.into_iter().all(|x| {
                if x == Shaped::DYNAMIC {
                    k += 1;
                    konst(ctx, c, k - 1).and_then(|x| x.scalar_i64()) == Some(want)
                } else {
                    x == want
                }
            }))
        };
        let zero_offsets = all(self.static_offsets, 1, 0)?;
        let unit_strides = all(self.static_strides, 1 + self.offsets.len() + self.sizes.len(), 1)?;
        let same_sizes = mixed(ctx, self.static_sizes, &self.sizes)? == mixed(ctx, inner.static_sizes, &inner.sizes)?;
        (zero_offsets && unit_strides && same_sizes && same).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

impl<'a> Fold<'a> for memref::LoadOp {
    /// 读常量全局（`memref.get_global` 取的、初值是 splat 的 `constant` 全局）→ splat 的元素值；全局按名字在外层 op 里找
    /// （上游 `SymbolTable::lookupNearestSymbolFrom`）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let gg = ssa.value(self.memref).defining::<memref::GetGlobalOp>()?;
        let AttrData::SymbolRef(path) = ctx.attr_data(gg.name) else { return None };
        let name = path.last()?;
        let global = ssa.op(op).ancestors().find_map(|p| {
            ssa.op(p).regions().iter().flat_map(|&r| ssa.region(r).blocks().to_vec()).flat_map(|b| ssa.block(b).ops().collect::<Vec<_>>()).find_map(|o| ssa.op(o).get::<memref::GlobalOp>().filter(|g| g.sym_name == ctx.sym_str(*name)))
        })?;
        if !global.constant {
            return None;
        }
        let c = mlirformat::Const::of(ctx, *(global.initial_value.as_ref()?))?;
        let v = c.splat_value()?;
        Some(alloc::vec![Folded::Attr(mlirformat::Const::scalar(v, self.result.clone()).into_attr(ctx))])
    }

    /// `load(cast(x))` → `load(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, result: ssa.value(ssa.op(op).results()[0]).ty(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::MemorySpaceCastOp {
    /// 源与目的类型相同（上游 `CastOpInterface` 的恒等折叠）
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.source).ty() == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// `memory_space_cast(memory_space_cast(v))` → `memory_space_cast(v)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let parent = ssa.op(ssa.value(self.source).defining_op()?).get::<memref::MemorySpaceCastOp>()?;
        Some(Self { source: parent.source, dest: ssa.value(ssa.op(op).results()[0]).ty(), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::PrefetchOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `prefetch(cast(x))` → `prefetch(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::RankOp {
    /// 有秩 → 秩的常量
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let n = Shaped::of(ssa.value(self.memref).ty(), ctx).and_then(|s| s.shape)?.len();
        Some(alloc::vec![index_attr(ctx, n as i64)])
    }
}

impl<'a> Fold<'a> for memref::ReinterpretCastOp {
    /// 偏移为 0、静态形状、类型不变 → 源
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if self.prev_source(ssa).is_some() {
            return None;
        }
        let res = ssa.value(ssa.op(op).results()[0]).ty();
        let static_shape = Shaped::of(res, ctx).and_then(|s| s.shape)?.iter().all(|d| matches!(d, Dim::Static(_)));
        let zero_offset = Const::ints_of(ctx, self.static_offsets)?.first() == Some(&0);
        (static_shape && ssa.value(self.source).ty() == res && zero_offset).then(|| alloc::vec![Folded::Value(self.source)])
    }

    /// `reinterpret_cast(reinterpret_cast(x))` / `reinterpret_cast(cast(x))` / `reinterpret_cast(偏移全 0 的 subview(x))`
    /// → `reinterpret_cast(x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let source = self.prev_source(ssa)?;
        Some(Self { source, result: ssa.value(ssa.op(op).results()[0]).ty(), ..self.clone() })
    }
}

trait PrevSource {
    fn prev_source(&self, ssa: &StaticSingleAssignment<'_>) -> Option<ValueId>;
}

impl PrevSource for memref::ReinterpretCastOp {
    fn prev_source(&self, ssa: &StaticSingleAssignment<'_>) -> Option<ValueId> {
        let ctx = ssa.ctx();
        let def = ssa.value(self.source).defining_op()?;
        if let Some(p) = ssa.op(def).get::<memref::ReinterpretCastOp>() {
            return Some(p.source);
        }
        if let Some(p) = ssa.op(def).get::<memref::CastOp>() {
            return Some(p.source);
        }
        let s = ssa.op(def).get::<memref::SubViewOp>()?;
        let zero_static = Const::ints_of(ctx, s.static_offsets)?.iter().all(|&o| o == 0);
        (zero_static && s.offsets.is_empty()).then_some(s.source)
    }
}

impl<'a> Fold<'a> for memref::StoreOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `store(v, cast(x))` → `store(v, x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::TransposeOp {
    /// 恒等置换且类型不变 → 输入
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let map = mlirformat::AffineMap::of(self.permutation, ctx)?;
        (map.is_identity() && ssa.value(self.in_).ty() == ssa.value(ssa.op(op).results()[0]).ty()).then(|| alloc::vec![Folded::Value(self.in_)])
    }

    /// `transpose(transpose(x))` → 合成置换后的一个 `transpose`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let inner = ssa.value(self.in_).defining::<memref::TransposeOp>()?;
        let (outer_map, inner_map) = (mlirformat::AffineMap::of(self.permutation, ctx)?, mlirformat::AffineMap::of(inner.permutation, ctx)?);
        Some(Self { in_: inner.in_, permutation: outer_map.compose(&inner_map).attr(ctx), ..self.clone() })
    }
}

impl<'a> Fold<'a> for memref::ViewOp {
    /// 类型不变、静态形状、字节偏移为常量 0 → 源
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let res = ssa.value(ssa.op(op).results()[0]).ty();
        let static_shape = Shaped::of(res, ctx).and_then(|s| s.shape)?.iter().all(|d| matches!(d, Dim::Static(_)));
        (static_shape && ssa.value(self.source).ty() == res && konst(ctx, c, 1).and_then(|x| x.scalar_i64()) == Some(0)).then(|| alloc::vec![Folded::Value(self.source)])
    }
}

impl<'a> Fold<'a> for memref::AtomicRMWOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        None
    }

    /// `atomic_rmw(v, cast(x))` → `atomic_rmw(v, x)`
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let memref = cast_source(ssa, self.memref)?;
        Some(Self { memref, result: ssa.value(ssa.op(op).results()[0]).ty(), ..self.clone() })
    }
}
