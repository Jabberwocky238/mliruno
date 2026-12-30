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
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{Entry, Table, Typed};
use mlircontext::{BlockId, Op, OpId, RegionId, Ty, ValueId};
use mlirformat::dialects;
use mlircontext::{At, StaticSingleAssignment};

/// 行为"分配一个可提升的槽"：按具体 op 实现
pub trait Allocation<'a>: Op {
    /// 可提升时：槽（指针值）与其中元素的类型
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)>;

    /// 在 `at` 处建出槽在第一次写之前读到的值（类型 `elem`）；建不出为 `None`
    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, at: At, elem: Ty) -> Option<ValueId>;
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
    fn loaded(&self, _ssa: &mut StaticSingleAssignment<'_>, _op: OpId, reaching: ValueId) -> ValueId {
        reaching
    }

    /// 写：写完后槽里的值，写的类型与槽不同时在 op 前插转换（窄的写与 `reaching` 拼起来）；缺省是写入的值（`None`）
    fn stored(&self, _ssa: &mut StaticSingleAssignment<'_>, _op: OpId, _reaching: ValueId) -> Option<ValueId> {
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
    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId;
}

pub trait RegionHandler: Send + Sync {
    fn promotable(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool;
    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)>;
    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId;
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

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        match ssa.op(op).get::<T>() {
            Some(t) => t.finalize(ssa, op, elem, reaching, has_stores, at_end),
            None => reaching,
        }
    }
}

impl<T: for<'a> PromotableRegion<'a> + 'static> Entry<T> for dyn RegionHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

pub trait AllocHandler: Send + Sync {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)>;
    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId>;
}

pub trait AccessHandler: Send + Sync {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access>;
    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId;
    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId>;
}

impl<T: for<'a> Allocation<'a>> AllocHandler for Typed<T> {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        ssa.op(op).get::<T>()?.slot(ssa, op)
    }

    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.default_value(ssa, at, elem)
    }
}

impl<T: for<'a> SlotAccess<'a>> AccessHandler for Typed<T> {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ssa.op(op).get::<T>()?.access(ssa, op, slot)
    }

    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        match ssa.op(op).get::<T>() {
            Some(t) => t.loaded(ssa, op, reaching),
            None => reaching,
        }
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.stored(ssa, op, reaching)
    }
}

/// op `T` 用到槽（操作数 `addr`）时对它的访问由 `access` 给（见 [`PromoteTable::discard`] / [`PromoteTable::forward`]）
struct ByAddr<T, F> {
    addr: F,
    access: fn(&StaticSingleAssignment<'_>, OpId) -> Access,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F: Fn(&T) -> ValueId + Send + Sync> AccessHandler for ByAddr<T, F> {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ((self.addr)(&ssa.op(op).get::<T>()?) == slot).then(|| (self.access)(ssa, op))
    }

    fn loaded(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, reaching: ValueId) -> ValueId {
        reaching
    }

    fn stored(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: ValueId) -> Option<ValueId> {
        None
    }
}

/// "可提升的内存槽"的注册表：分配 op 与访存 op 各一张（完整 op 名 → 实现）。由用到它的 pass 保存
impl<T: for<'a> Allocation<'a> + 'static> Entry<T> for dyn AllocHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl<T: for<'a> SlotAccess<'a> + 'static> Entry<T> for dyn AccessHandler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

#[derive(Default)]
pub struct PromoteTable {
    allocs: Table<dyn AllocHandler>,
    accesses: Table<dyn AccessHandler>,
    regions: Table<dyn RegionHandler>,
}

impl PromoteTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        t.add_allocation::<dialects::memref::AllocaOp>().add_access::<dialects::memref::LoadOp>().add_access::<dialects::memref::StoreOp>();
        t.add_allocation::<dialects::llvm::AllocaOp>();
        t.llvm();
        t.add_region::<dialects::scf::ExecuteRegion>().add_region::<dialects::scf::For>().add_region::<dialects::scf::If>().add_region::<dialects::scf::IndexSwitch>();
        t.add_region::<dialects::scf::While>().add_region::<dialects::scf::ForallOp>().add_region::<dialects::scf::ParallelOp>().add_region::<dialects::scf::ReduceOp>();
        t
    }

    /// 登记分配 op `T`（同名的旧登记被替换）
    pub fn add_allocation<T: for<'a> Allocation<'a> + 'static>(&mut self) -> &mut Self {
        self.allocs.add::<T>();
        self
    }

    /// 登记访存 op `T`（同名的旧登记被替换）
    pub fn add_access<T: for<'a> SlotAccess<'a> + 'static>(&mut self) -> &mut Self {
        self.accesses.add::<T>();
        self
    }

    /// 登记访存 op `T`：地址是 `addr` 的用法为 [`Access::Discard`]
    fn discard<T: Op + 'static>(&mut self, addr: impl Fn(&T) -> ValueId + Send + Sync + 'static) {
        self.accesses.push(Typed::<T>::name(), Box::new(ByAddr { addr, access: |_, _| Access::Discard, _o: PhantomData }));
    }

    /// 登记访存 op `T`：地址是 `addr` 的用法为 [`Access::Forward`]（结果是别名）
    fn forward<T: Op + 'static>(&mut self, addr: impl Fn(&T) -> ValueId + Send + Sync + 'static) {
        self.accesses.push(Typed::<T>::name(), Box::new(ByAddr { addr, access: |ssa, op| Access::Forward(ssa.op(op).results()[0]), _o: PhantomData }));
    }

    /// 登记可提升区域的 op `T`（同名的旧登记被替换）
    pub fn add_region<T: for<'a> PromotableRegion<'a> + 'static>(&mut self) -> &mut Self {
        self.regions.add::<T>();
        self
    }

    /// `op` 的子 region `region` 能否提升；没登记为 `false`
    pub(crate) fn region_promotable(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, region: RegionId, has_stores: bool) -> bool {
        self.regions.handler(ssa, op).is_some_and(|h| h.promotable(ssa, op, region, has_stores))
    }

    /// 见 [`PromotableRegion::setup`]
    pub(crate) fn setup_region(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.regions.get(&name).map_or_else(Vec::new, |h| h.setup(ssa, op, elem, reaching, has_stores))
    }

    /// 见 [`PromotableRegion::finalize`]
    pub(crate) fn finalize_region(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.regions.get(&name).map_or(reaching, |h| h.finalize(ssa, op, elem, reaching, has_stores, at_end))
    }

    /// `op` 分出的可提升的槽与元素类型；不是登记的分配 op 或不可提升为 `None`
    pub(crate) fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        self.allocs.handler(ssa, op)?.slot(ssa, op)
    }

    /// 由分配 op `op` 在 `at` 处建出槽的初值
    pub(crate) fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, at: At, elem: Ty) -> Option<ValueId> {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.allocs.get(&name)?.default_value(ssa, op, at, elem)
    }

    /// `op` 对槽 `slot` 的访问；没登记或不可提升为 `None`
    pub(crate) fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        self.accesses.handler(ssa, op)?.access(ssa, op, slot)
    }

    /// 读 op `op` 读到的值（槽里当前是 `reaching`），见 [`SlotAccess::loaded`]
    pub(crate) fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.accesses.get(&name).map_or(reaching, |h| h.loaded(ssa, op, reaching))
    }

    /// 写 op `op` 写完后槽里的值，见 [`SlotAccess::stored`]
    pub(crate) fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let name = String::from(ssa.ctx().sym_str(ssa.op(op).data().name()));
        self.accesses.get(&name)?.stored(ssa, op, reaching)
    }
}
