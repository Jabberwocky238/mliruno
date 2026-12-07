//! 行为"可提升的内存槽"（mem2reg 用；MLIR 的 `PromotableAllocationOpInterface` / `PromotableMemOpInterface` 的最小子集）。
//!
//! - 分配 op（[`Allocation`]）：分出的内存能否当作一个标量槽、槽里元素的类型、第一次写之前读到的值。
//! - 访存 op（[`SlotAccess`]）：对某个槽是读（结果即读到的值）还是写（写进去的值）；别的用法（如把槽本身存起来）不能提升。
//!
//! 槽的每个使用者都要登记为访存 op 且用法可提升，槽才会被提升。

mod memref;
mod llvm;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{Op, OpId, Type, ValueId};
use mlirformat::{At, SsaCfg};

/// 行为"分配一个可提升的槽"：按具体 op 实现
pub trait Allocation<'a>: Op<'a> {
    /// 可提升时：槽（指针值）与其中元素的类型
    fn slot(&self, ssa: &SsaCfg<'a>, op: OpId) -> Option<(ValueId, Type<'static>)>;

    /// 在 `at` 处建出槽在第一次写之前读到的值（类型 `elem`）；建不出为 `None`
    fn default_value(&self, ssa: &mut SsaCfg<'a>, at: At, elem: &Type<'static>) -> Option<ValueId>;
}

/// 访存 op 对一个槽做了什么
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// 读：读到的值（op 的结果）
    Load(ValueId),
    /// 写：写进去的值
    Store(ValueId),
}

/// 行为"访问槽"：按具体 op 实现
pub trait SlotAccess<'a>: Op<'a> {
    /// 本 op（位于 `op`）对槽 `slot` 的访问；用法不可提升为 `None`
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access>;
}

trait AllocHandler: Send + Sync {
    fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)>;
    fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId>;
}

trait AccessHandler: Send + Sync {
    fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access>;
}

struct Typed<T>(PhantomData<fn() -> T>);

impl<T: for<'a> Allocation<'a>> AllocHandler for Typed<T> {
    fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        ssa.get::<T>(op)?.slot(ssa, op)
    }

    fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId> {
        ssa.get::<T>(op)?.default_value(ssa, at, elem)
    }
}

impl<T: for<'a> SlotAccess<'a>> AccessHandler for Typed<T> {
    fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ssa.get::<T>(op)?.access(ssa, op, slot)
    }
}

/// "可提升的内存槽"的注册表：分配 op 与访存 op 各一张（完整 op 名 → 实现）。由用到它的 pass 保存
#[derive(Default)]
pub struct PromoteTable {
    allocs: BTreeMap<String, Box<dyn AllocHandler>>,
    accesses: BTreeMap<String, Box<dyn AccessHandler>>,
}

fn full_name<T: Op<'static>>() -> String {
    alloc::format!("{}.{}", T::DIALECT, T::NAME)
}

impl PromoteTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        memref::register(&mut t);
        llvm::register(&mut t);
        t
    }

    /// 登记分配 op `T`（同名的旧登记被替换）
    pub fn add_allocation<T: for<'a> Allocation<'a> + 'static>(&mut self) -> &mut Self {
        self.allocs.insert(full_name::<T>(), Box::new(Typed::<T>(PhantomData)));
        self
    }

    /// 登记访存 op `T`（同名的旧登记被替换）
    pub fn add_access<T: for<'a> SlotAccess<'a> + 'static>(&mut self) -> &mut Self {
        self.accesses.insert(full_name::<T>(), Box::new(Typed::<T>(PhantomData)));
        self
    }

    /// `op` 分出的可提升的槽与元素类型；不是登记的分配 op 或不可提升为 `None`
    pub(crate) fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        self.allocs.get(&**ssa.op(op).name())?.slot(ssa, op)
    }

    /// 由分配 op `op` 在 `at` 处建出槽的初值
    pub(crate) fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId> {
        let name = String::from(&**ssa.op(op).name());
        self.allocs.get(&name)?.default_value(ssa, op, at, elem)
    }

    /// `op` 对槽 `slot` 的访问；没登记或不可提升为 `None`
    pub(crate) fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        self.accesses.get(&**ssa.op(op).name())?.access(ssa, op, slot)
    }
}
