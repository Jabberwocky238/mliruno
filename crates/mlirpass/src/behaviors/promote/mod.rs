//! 行为"可提升的内存槽"（mem2reg 用；MLIR 的 `PromotableAllocationOpInterface` / `PromotableMemOpInterface` 的最小子集）。
//!
//! - 分配 op（[`Allocation`]）：分出的内存能否当作一个标量槽、槽里元素的类型、第一次写之前读到的值。
//! - 访存 op（[`SlotAccess`]）：对某个槽是读（结果即读到的值）、写（写进去的值）、可删的用法（只用到地址），
//!   还是转出一个地址别名（别名的用法也得可删）；别的用法（如把槽本身存起来）不能提升。
//!
//! - 可提升区域的 op（[`PromotableRegion`]）：槽在它的子 region 里被读写时，怎样把槽里的值传进子 region、
//!   再从出口传出来（MLIR `PromotableRegionOpInterface`）。
//!
//! 槽的每个使用者都要登记为访存 op 且用法可提升，所在 region 沿父链都由可提升区域的 op 持有，槽才会被提升。

mod memref;
mod llvm;
mod scf;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{Behaviors, OpRow, Typed};
use mlircontext::{BlockId, Op, OpId, RegionId, Ty, ValueId};
use mlirformat::{dialects, Dialects};
use mlircontext::{At, StaticSingleAssignment};

/// 行为"分配一个可提升的槽"：按具体 op 实现
pub trait Allocation<'a>: Op {
    /// 可提升时：槽（指针值）与其中元素的类型
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)>;

    /// 在 `at` 处建出槽在第一次写之前读到的值（类型 `elem`）；建不出为 `None`
    fn default_value(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, at: At, elem: Ty) -> Option<ValueId>;
}

/// 访存 op 对一个槽做了什么
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// 读：读到的值（op 的结果）
    Load(ValueId),
    /// 写：写进去的值（写入值由 [`SlotAccess::stored`] 算出的 op 可给任意占位）
    Store(ValueId),
    /// 读但没有结果（如从槽里 `memcpy` 出去）：提升时由 [`SlotAccess::loaded`] 用槽里当前的值改写成别的 op
    Read,
    /// 只用到槽的地址、提升后可以删掉（MLIR 里 `canUsesBeRemoved` 为真的 `lifetime` / `invariant` 一类）
    Discard,
    /// 结果是槽地址的别名（零偏移的 `getelementptr`、指针转换等）；结果的每个使用者都得是 `Discard` / `Forward`，
    /// 提升后连同使用者一起删掉（不经别名读写）
    Forward(ValueId),
}

/// 行为"访问槽"：按具体 op 实现
pub trait SlotAccess<'a>: Op {
    /// 本 op（位于 `op`）对槽 `slot` 的访问；用法不可提升为 `None`
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access>;

    /// 读：槽里当前的值 `reaching`（类型为槽的元素类型）变成本 op 读到的值，类型不同时在 op 前插转换；缺省原样
    fn loaded(&self, _dialects: &Dialects, _ssa: &mut StaticSingleAssignment<'_>, _op: OpId, reaching: ValueId) -> ValueId {
        reaching
    }

    /// 写：写完后槽里的值，写的类型与槽不同时在 op 前插转换（窄的写与 `reaching` 拼起来）；缺省是写入的值（`None`）
    fn stored(&self, _dialects: &Dialects, _ssa: &mut StaticSingleAssignment<'_>, _op: OpId, _reaching: ValueId) -> Option<ValueId> {
        None
    }
}

/// 行为"子 region 里的槽可以提升"：按具体 op 实现（MLIR `PromotableRegionOpInterface`）
pub trait PromotableRegion<'a>: Op {
    /// 子 region `region` 能否提升（`has_stores`：里面写了槽）
    fn promotable(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool;

    /// 进入前：槽里的值是 `reaching`，给出各要处理的子 region 入口处槽里的值；可以原地改 op（加迭代参数、块参数）
    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)>;

    /// 子 region 都处理完后：`at_end` 是各块出口处槽里的值，给出 op 之后槽里的值；可以把 op 换成多了结果的新 op
    fn finalize(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId;
}

pub trait RegionHandler: Send + Sync {
    fn promotable(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool;
    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)>;
    fn finalize(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId;
}

impl<T: for<'a> PromotableRegion<'a>> RegionHandler for Typed<T> {
    fn promotable(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool {
        ssa.op(op).get::<T>().is_some_and(|t| t.promotable(ssa, op, region, has_stores))
    }

    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        match ssa.op(op).get::<T>() {
            Some(t) => t.setup(ssa, op, elem, reaching, has_stores),
            None => Vec::new(),
        }
    }

    fn finalize(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        match ssa.op(op).get::<T>() {
            Some(t) => t.finalize(dialects, ssa, op, elem, reaching, has_stores, at_end),
            None => reaching,
        }
    }
}

pub trait AllocHandler: Send + Sync {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)>;
    fn default_value(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId>;
}

pub trait AccessHandler: Send + Sync {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access>;
    fn loaded(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId;
    fn stored(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId>;
}

impl<T: for<'a> Allocation<'a>> AllocHandler for Typed<T> {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        ssa.op(op).get::<T>()?.slot(ssa, op)
    }

    fn default_value(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.default_value(dialects, ssa, at, elem)
    }
}

impl<T: for<'a> SlotAccess<'a>> AccessHandler for Typed<T> {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ssa.op(op).get::<T>()?.access(ssa, op, slot)
    }

    fn loaded(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        match ssa.op(op).get::<T>() {
            Some(t) => t.loaded(dialects, ssa, op, reaching),
            None => reaching,
        }
    }

    fn stored(&self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.stored(dialects, ssa, op, reaching)
    }
}

/// op `T` 用到槽（操作数 `addr`）时对它的访问由 `access` 给（见 [`OpRow::slot_discard`] / [`OpRow::slot_forward`]）
struct ByAddr<T, F> {
    addr: F,
    access: fn(&StaticSingleAssignment<'_>, OpId) -> Access,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F: Fn(&T) -> ValueId + Send + Sync> AccessHandler for ByAddr<T, F> {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ((self.addr)(&ssa.op(op).get::<T>()?) == slot).then(|| (self.access)(ssa, op))
    }

    fn loaded(&self, _: &Dialects, _: &mut StaticSingleAssignment<'_>, _: OpId, reaching: ValueId) -> ValueId {
        reaching
    }

    fn stored(&self, _: &Dialects, _: &mut StaticSingleAssignment<'_>, _: OpId, _: ValueId) -> Option<ValueId> {
        None
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记 [`Allocation`]：分配 op
    pub fn allocation(self) -> Self
    where
        T: for<'a> Allocation<'a>,
    {
        self.set(|r| r.allocation = Some(Box::new(Typed::<T>::new())))
    }

    /// 登记 [`SlotAccess`]：访存 op
    pub fn slot_access(self) -> Self
    where
        T: for<'a> SlotAccess<'a>,
    {
        self.set(|r| r.slot_access = Some(Box::new(Typed::<T>::new())))
    }

    /// 登记访存 op：地址是 `addr` 的用法为 [`Access::Discard`]
    fn slot_discard(self, addr: impl Fn(&T) -> ValueId + Send + Sync + 'static) -> Self {
        self.set(|r| r.slot_access = Some(Box::new(ByAddr { addr, access: |_, _| Access::Discard, _o: PhantomData::<fn() -> T> })))
    }

    /// 登记访存 op：地址是 `addr` 的用法为 [`Access::Forward`]（结果是别名）
    fn slot_forward(self, addr: impl Fn(&T) -> ValueId + Send + Sync + 'static) -> Self {
        self.set(|r| r.slot_access = Some(Box::new(ByAddr { addr, access: |ssa, op| Access::Forward(ssa.op(op).results()[0]), _o: PhantomData::<fn() -> T> })))
    }

    /// 登记 [`PromotableRegion`]：可提升区域的 op
    pub fn promotable_region(self) -> Self
    where
        T: for<'a> PromotableRegion<'a>,
    {
        self.set(|r| r.promotable_region = Some(Box::new(Typed::<T>::new())))
    }
}

/// 上游方言的登记
pub(super) fn register(b: &mut Behaviors) {
    use dialects::{memref, scf};
    b.op::<memref::AllocaOp>().allocation();
    b.op::<memref::LoadOp>().slot_access();
    b.op::<memref::StoreOp>().slot_access();
    llvm::register(b);
    b.op::<scf::ExecuteRegion>().promotable_region();
    b.op::<scf::For>().promotable_region();
    b.op::<scf::If>().promotable_region();
    b.op::<scf::IndexSwitch>().promotable_region();
    b.op::<scf::While>().promotable_region();
    b.op::<scf::ForallOp>().promotable_region();
    b.op::<scf::ParallelOp>().promotable_region();
    b.op::<scf::ReduceOp>().promotable_region();
}

/// [`Behaviors`] 里"可提升的内存槽"三列：分配 op、访存 op、可提升区域的 op
#[derive(Clone, Copy)]
pub struct Promotes<'b>(&'b Behaviors);

impl Behaviors {
    /// "可提升的内存槽"三列
    pub fn promote(&self) -> Promotes<'_> {
        Promotes(self)
    }
}

impl<'b> Promotes<'b> {
    fn allocation(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn AllocHandler> {
        self.0.row(ssa, op)?.allocation.as_deref()
    }

    fn slot_access(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn AccessHandler> {
        self.0.row(ssa, op)?.slot_access.as_deref()
    }

    fn region(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn RegionHandler> {
        self.0.row(ssa, op)?.promotable_region.as_deref()
    }

    /// `op` 的子 region `region` 能否提升；没登记为 `false`
    pub(crate) fn region_promotable(self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool {
        self.region(ssa, op).is_some_and(|h| h.promotable(ssa, op, region, has_stores))
    }

    /// 见 [`PromotableRegion::setup`]
    pub(crate) fn setup_region(self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        self.region(ssa, op).map_or_else(Vec::new, |h| h.setup(ssa, op, elem, reaching, has_stores))
    }

    /// 见 [`PromotableRegion::finalize`]
    pub(crate) fn finalize_region(self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        self.region(ssa, op).map_or(reaching, |h| h.finalize(dialects, ssa, op, elem, reaching, has_stores, at_end))
    }

    /// `op` 分出的可提升的槽与元素类型；不是登记的分配 op 或不可提升为 `None`
    pub(crate) fn slot(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        self.allocation(ssa, op)?.slot(ssa, op)
    }

    /// 由分配 op `op` 在 `at` 处建出槽的初值
    pub(crate) fn default_value(self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId> {
        self.allocation(ssa, op)?.default_value(dialects, ssa, op, at, elem)
    }

    /// `op` 对槽 `slot` 的访问；没登记或不可提升为 `None`
    pub(crate) fn access(self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        self.slot_access(ssa, op)?.access(ssa, op, slot)
    }

    /// 读 op `op` 读到的值（槽里当前是 `reaching`），见 [`SlotAccess::loaded`]
    pub(crate) fn loaded(self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        self.slot_access(ssa, op).map_or(reaching, |h| h.loaded(dialects, ssa, op, reaching))
    }

    /// 写 op `op` 写完后槽里的值，见 [`SlotAccess::stored`]
    pub(crate) fn stored(self, dialects: &Dialects, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        self.slot_access(ssa, op)?.stored(dialects, ssa, op, reaching)
    }
}
