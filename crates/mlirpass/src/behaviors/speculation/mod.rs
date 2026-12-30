//! 行为"可推测执行"（上游 `ConditionallySpeculatable::getSpeculatability`，`isSpeculatable` / `isPure`）。
//!
//! 按 trait 生效，不按 op 名分派：
//! - trait 位 `AlwaysSpeculatableImplTrait`：可推测；`RecursivelySpeculatableImplTrait`：各 region 顶层的 op 都可推测时可推测；
//! - trait 位 `LinalgOp`（linalg 结构化 op 一族）：纯张量语义时递归可推测（上游 `getGenericSpeculatabilityImpl`）；
//! - 其余 op 按具体结构体实现 [`Speculate`]，用 [`OpRow::speculate`] 登记；
//!   没登记的不可推测。

mod upstream;

use alloc::boxed::Box;
use core::marker::PhantomData;

use mlircontext::{Attr, Context, Op, OpId, Traits, ValueId};
use mlirformat::{Const, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::Dialects;

use super::{Behaviors, Folds, OpRow, Typed};
pub(super) use upstream::register;
use crate::behaviors::MemEffects;

/// 能否推测执行（上游 `Speculation::Speculatability`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speculatability {
    /// 不可推测
    Not,
    /// 可推测
    Speculatable,
    /// 各 region 顶层的 op 都可推测时可推测
    Recursive,
}

impl Speculatability {
    /// 条件成立时可推测，否则不可
    pub fn when(c: bool) -> Self {
        if c { Self::Speculatable } else { Self::Not }
    }

    /// 条件成立时递归可推测，否则不可
    pub fn recursive_when(c: bool) -> Self {
        if c { Self::Recursive } else { Self::Not }
    }
}

/// 判断时可用的查询：常量操作数、类型
pub struct SpecCx<'c, 's> {
    ctx: &'c Context,
    ssa: &'c StaticSingleAssignment<'s>,
    fold: Folds<'c>,
}

impl<'c, 's> SpecCx<'c, 's> {
    pub fn ssa(&self) -> &'c StaticSingleAssignment<'_> {
        self.ssa
    }

    /// 值 `v` 是整数常量（标量或 splat）时它的有符号值
    pub fn int(&self, ctx: &Context, v: ValueId) -> Option<i128> {
        let d = self.ssa.value(v).defining_op()?;
        int_of(ctx, self.fold.constant_value(self.ctx, self.ssa, d)?)
    }

    /// 操作数、结果里都没有 memref（上游 `hasPureTensorSemantics`）
    pub fn tensor_semantics(&self, ctx: &Context, o: OpId) -> bool {
        let memref = |v: &ValueId| Shaped::memref(self.ssa.value(*v).ty(), ctx).is_some();
        !self.ssa.op(o).operands().iter().any(memref) && !self.ssa.op(o).results().iter().any(memref)
    }

    /// 张量操作数、结果的形状都是静态的
    pub fn all_static(&self, ctx: &Context, o: OpId) -> bool {
        self.ssa.op(o).operands().iter().chain(self.ssa.op(o).results()).all(|&v| {
            let ty = self.ssa.value(v).ty();
            Shaped::of(ty, ctx).is_none() || Shaped::of(ty, ctx).and_then(|s| s.shape).is_some_and(|d| d.iter().all(|x| matches!(x, mlircontext::Dim::Static(_))))
        })
    }
}

/// 行为"可推测执行"：按具体 op 结构体实现（上游各 op 的 `getSpeculatability`）
pub trait Speculate<'a>: Op {
    /// 这个 op（编号 `o`）能否推测执行
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability;
}

/// 表里的一项：知道具体类型
pub trait SpeculateHandler: Send + Sync {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability;
}

/// op `T` 能否推测由函数 `f` 给的一项（见 [`OpRow::speculate_with`]）
struct ByFn<T, F> {
    f: F,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F: Fn(&T, &SpecCx<'_, '_>, OpId) -> Speculatability + Send + Sync> SpeculateHandler for ByFn<T, F> {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability {
        cx.ssa.op(o).get::<T>().map_or(Speculatability::Not, |t| (self.f)(&t, cx, o))
    }
}

impl<T: for<'a> Speculate<'a>> SpeculateHandler for Typed<T> {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability {
        cx.ssa.op(o).get::<T>().map_or(Speculatability::Not, |t| t.speculatability(cx, o))
    }
}

/// "可推测执行"一列的视图
#[derive(Clone, Copy)]
pub struct Speculates<'b>(&'b Behaviors);

impl Speculates<'_> {
    /// `op` 登记的判断给出的结论；没登记的不可推测
    pub fn speculatability(self, cx: &SpecCx<'_, '_>, op: OpId) -> Speculatability {
        self.0.row(cx.ssa, op).and_then(|r| r.speculate.as_deref()).map_or(Speculatability::Not, |h| h.speculatability(cx, op))
    }
}

impl Behaviors {
    /// "可推测执行"一列（条件可推测的 op 各自的判断）
    #[inline]
    pub fn speculate(&self) -> Speculates<'_> {
        Speculates(self)
    }

    /// 能否推测执行、是否纯（上游 `isSpeculatable` / `isPure`）
    pub(crate) fn speculation(&self) -> Speculation<'_> {
        Speculation { behaviors: self }
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记能否推测执行
    pub fn speculate(self) -> Self
    where
        T: for<'a> Speculate<'a>,
    {
        self.set(|r| r.speculate = Some(Box::new(Typed::<T>::new())))
    }

    /// 登记能否推测执行，由 `f` 给：一行就写完的用它，不各写一份 [`Speculate`]
    pub fn speculate_with(self, f: impl Fn(&T, &SpecCx<'_, '_>, OpId) -> Speculatability + Send + Sync + 'static) -> Self {
        self.set(|r| r.speculate = Some(Box::new(ByFn { f, _o: PhantomData })))
    }
}

/// 借用一份行为表判断 op 能否推测执行
pub(crate) struct Speculation<'b> {
    behaviors: &'b Behaviors,
}

impl Speculation<'_> {
    /// 上游 `isPure`：可推测执行且没有内存副作用
    pub(crate) fn pure(&self, ctx: &Context, dialects: &Dialects, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        self.speculatable(ctx, ssa, o) && dialects.is_free(ctx, ssa, o)
    }

    /// 上游 `isSpeculatable`
    pub(crate) fn speculatable(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        let op = ssa.op(o).data();
        if ctx.has_trait(op, Traits::ALWAYS_SPECULATABLE_IMPL_TRAIT) {
            return true;
        }
        if ctx.has_trait(op, Traits::RECURSIVELY_SPECULATABLE_IMPL_TRAIT) {
            return self.region_speculatable(ctx, ssa, o);
        }
        let cx = SpecCx { ctx, ssa, fold: self.behaviors.fold() };
        let s = if ctx.has_trait(op, Traits::LINALG_OP) {
            Speculatability::recursive_when(cx.tensor_semantics(ctx, o))
        } else {
            self.behaviors.speculate().speculatability(&cx, o)
        };
        match s {
            Speculatability::Not => false,
            Speculatability::Speculatable => true,
            Speculatability::Recursive => self.region_speculatable(ctx, ssa, o),
        }
    }

    /// 各 region 顶层的 op 都可推测
    fn region_speculatable(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        ssa.op(o).regions().iter().all(|&r| ssa.region(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|x| self.speculatable(ctx, ssa, x))))
    }
}

/// 整数常量（标量或 splat）的有符号值
fn int_of(ctx: &Context, a: Attr) -> Option<i128> {
    let k = Const::of(ctx, a)?;
    let v = *k.values.first()?;
    if k.values.iter().any(|x| *x != v) {
        return None;
    }
    Some(v.int()?.signed())
}
