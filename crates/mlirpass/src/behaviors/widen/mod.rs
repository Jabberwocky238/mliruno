//! 行为"逐元素运算可以按道做"（循环向量化把标量 op 换成同一个 op 的向量版；SPEC 12.20）。
//!
//! 一类 op 共有的能力，按具体 op 实现（`llvm.rs`）：问目标时用哪个 [`VecOp`]、道宽多少、是不是浮点，
//! 以及给定按道的操作数与结果类型时建出向量版。向量化 pass 只查表，不为单个 op 写分支。

mod llvm;

use alloc::boxed::Box;
use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{Op, OpId, Ty, ValueId};
use mlircontext::{At, StaticSingleAssignment};

use super::{Entry, ReduceKind, Table, Typed, VecOp};

/// 问目标的内容：[`VecOp`]、道宽（位）、是否浮点道
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lanes {
    pub op: VecOp,
    pub lane: u32,
    pub float: bool,
}

/// 能作循环归约的运算：可交换可结合的整数运算（按道累加、收尾横向归约），或浮点的有序归约（不能重排，逐道按原序累加）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reduction {
    Int(ReduceKind),
    Ordered,
}

/// 行为"逐元素、可按道做"：按具体 op 实现
pub trait Widen<'a>: Op {
    /// 位于 `op` 的本 op 换成向量版时问目标的内容；这一个实例做不了（类型不对等）为 `None`
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes>;

    /// 在 `at` 处建出本 op 的向量版：操作数依次换成 `xs`，结果类型换成 `res`；给出结果
    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId;

    /// 本 op 作循环归约时的种类与两个操作数；不能作归约为 `None`（缺省）
    fn reduction(&self) -> Option<(Reduction, ValueId, ValueId)> {
        None
    }
}

/// 表项：从 `StaticSingleAssignment` 取出具体 op 再调 [`Widen`]
pub trait WidenHandler: Send + Sync {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes>;
    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, xs: &[ValueId], res: Ty, at: At) -> Option<ValueId>;
    fn reduction(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Reduction, ValueId, ValueId)>;
}

impl<T: for<'a> Widen<'a>> WidenHandler for Typed<T> {
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        ssa.op(op).get::<T>()?.lanes(ssa, op)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, xs: &[ValueId], res: Ty, at: At) -> Option<ValueId> {
        let t = ssa.op(op).get::<T>()?;
        Some(t.widen(ssa, xs, res, at))
    }

    fn reduction(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Reduction, ValueId, ValueId)> {
        ssa.op(op).get::<T>()?.reduction()
    }
}

/// op `T` 的三个行为由函数给：道、向量版的结构体、归约（见 [`WidenTable::on`] / [`WidenTable::reducible`]）
struct ByFn<T, L, W, R> {
    lanes: L,
    wide: W,
    reduction: R,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, L, W, R> WidenHandler for ByFn<T, L, W, R>
where
    L: Fn(&T, &StaticSingleAssignment<'_>, OpId) -> Option<Lanes> + Send + Sync,
    W: Fn(&T, &[ValueId], Ty) -> T + Send + Sync,
    R: Fn(&T) -> Option<(Reduction, ValueId, ValueId)> + Send + Sync,
{
    fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        (self.lanes)(&ssa.op(op).get::<T>()?, ssa, op)
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, xs: &[ValueId], res: Ty, at: At) -> Option<ValueId> {
        let state = (self.wide)(&ssa.op(op).get::<T>()?, xs, res).to_op(ssa.ctx());
        let o = ssa.create(state);
        ssa.op_mut(o).insert(at);
        Some(ssa.op(o).results()[0])
    }

    fn reduction(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Reduction, ValueId, ValueId)> {
        (self.reduction)(&ssa.op(op).get::<T>()?)
    }
}

impl<T: for<'a> Widen<'a> + 'static> Entry<T> for dyn WidenHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "可按道做的逐元素 op"的注册表（完整 op 名 → 实现）。由用到它的 pass 保存
#[derive(Default)]
pub struct WidenTable {
    ops: Table<dyn WidenHandler>,
}

impl WidenTable {
    /// 登记了 llvm 方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        llvm::register(&mut t);
        t
    }

    /// 登记 op `T`
    pub fn add<T: for<'a> Widen<'a> + 'static>(&mut self) -> &mut Self {
        self.ops.add::<T>();
        self
    }

    /// 登记 op `T`（不能作归约）：`lanes` 见 [`Widen::lanes`]，`wide` 由操作数与结果类型给出向量版的结构体
    fn on<T: Op + 'static>(
        &mut self,
        lanes: impl Fn(&T, &StaticSingleAssignment<'_>, OpId) -> Option<Lanes> + Send + Sync + 'static,
        wide: impl Fn(&T, &[ValueId], Ty) -> T + Send + Sync + 'static,
    ) {
        self.ops.push(Typed::<T>::name(), Box::new(ByFn { lanes, wide, reduction: |_: &T| None, _o: PhantomData }));
    }

    /// 同 [`WidenTable::on`]，还能作循环归约（见 [`Widen::reduction`]）
    fn reducible<T: Op + 'static>(
        &mut self,
        lanes: impl Fn(&T, &StaticSingleAssignment<'_>, OpId) -> Option<Lanes> + Send + Sync + 'static,
        wide: impl Fn(&T, &[ValueId], Ty) -> T + Send + Sync + 'static,
        reduction: impl Fn(&T) -> (Reduction, ValueId, ValueId) + Send + Sync + 'static,
    ) {
        self.ops.push(Typed::<T>::name(), Box::new(ByFn { lanes, wide, reduction: move |o: &T| Some(reduction(o)), _o: PhantomData }));
    }

    /// 登记过
    pub(crate) fn covers(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.ops.handler(ssa, op).is_some()
    }

    /// 见 [`Widen::lanes`]；没登记为 `None`
    pub(crate) fn lanes(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Lanes> {
        self.ops.handler(ssa, op)?.lanes(ssa, op)
    }

    /// 见 [`Widen::reduction`]；没登记为 `None`
    pub(crate) fn reduction(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Reduction, ValueId, ValueId)> {
        self.ops.handler(ssa, op)?.reduction(ssa, op)
    }

    /// 见 [`Widen::widen`]；没登记为 `None`
    pub(crate) fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, xs: &[ValueId], res: Ty, at: At) -> Option<ValueId> {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.ops.get(&name)?.widen(ssa, op, xs, res, at)
    }
}
