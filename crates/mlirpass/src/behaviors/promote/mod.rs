//! 行为"可提升的内存槽"（mem2reg 用；MLIR 的 `PromotableAllocationOpInterface` / `PromotableMemOpInterface` 的最小子集）。
//!
//! - 分配 op（[`Allocation`]）：分出的内存能否当作一个标量槽、槽里元素的类型、第一次写之前读到的值。
//! - 访存 op（[`SlotAccess`]）：对某个槽是读（结果即读到的值）、写（写进去的值）、可删的用法（只用到地址），
//!   还是转出一个地址别名（别名的用法也得可删）；别的用法（如把槽本身存起来）不能提升。
//!
//! 槽的每个使用者都要登记为访存 op 且用法可提升，槽才会被提升。

mod memref;
mod llvm;

use alloc::boxed::Box;
use alloc::string::String;

use super::{Entry, Table, Typed};
use mlircontext::{Op, OpId, Type, ValueId};
use mlirformat::dialects;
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
pub trait SlotAccess<'a>: Op<'a> {
    /// 本 op（位于 `op`）对槽 `slot` 的访问；用法不可提升为 `None`
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access>;

    /// 读：槽里当前的值 `reaching`（类型为槽的元素类型）变成本 op 读到的值，类型不同时在 op 前插转换；缺省原样
    fn loaded(&self, _ssa: &mut SsaCfg<'a>, _op: OpId, reaching: ValueId) -> ValueId {
        reaching
    }

    /// 写：写完后槽里的值，写的类型与槽不同时在 op 前插转换（窄的写与 `reaching` 拼起来）；缺省是写入的值（`None`）
    fn stored(&self, _ssa: &mut SsaCfg<'a>, _op: OpId, _reaching: ValueId) -> Option<ValueId> {
        None
    }
}

pub trait AllocHandler: Send + Sync {
    fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)>;
    fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId>;
}

pub trait AccessHandler: Send + Sync {
    fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access>;
    fn loaded(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> ValueId;
    fn stored(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> Option<ValueId>;
}

impl<T: for<'a> Allocation<'a>> AllocHandler for Typed<T> {
    fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        ssa.op(op).get::<T>()?.slot(ssa, op)
    }

    fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.default_value(ssa, at, elem)
    }
}

impl<T: for<'a> SlotAccess<'a>> AccessHandler for Typed<T> {
    fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        ssa.op(op).get::<T>()?.access(ssa, op, slot)
    }

    fn loaded(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> ValueId {
        match ssa.op(op).get::<T>() {
            Some(t) => t.loaded(ssa, op, reaching),
            None => reaching,
        }
    }

    fn stored(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.stored(ssa, op, reaching)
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
        t.add_allocation::<dialects::llvm::AllocaOp>().add_access::<dialects::llvm::LoadOp>().add_access::<dialects::llvm::StoreOp>();
        t.add_access::<dialects::llvm::LifetimeStartOp>().add_access::<dialects::llvm::LifetimeEndOp>();
        t.add_access::<dialects::llvm::InvariantStartOp>().add_access::<dialects::llvm::InvariantEndOp>().add_access::<dialects::llvm::DbgDeclareOp>();
        t.add_access::<dialects::llvm::BitcastOp>().add_access::<dialects::llvm::AddrSpaceCastOp>().add_access::<dialects::llvm::GEPOp>();
        t.add_access::<dialects::llvm::LaunderInvariantGroupOp>().add_access::<dialects::llvm::StripInvariantGroupOp>();
        t.add_access::<dialects::llvm::MemsetOp>().add_access::<dialects::llvm::MemsetInlineOp>();
        t.add_access::<dialects::llvm::MemcpyOp>().add_access::<dialects::llvm::MemcpyInlineOp>().add_access::<dialects::llvm::MemmoveOp>();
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

    /// `op` 分出的可提升的槽与元素类型；不是登记的分配 op 或不可提升为 `None`
    pub(crate) fn slot(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        self.allocs.handler(ssa, op)?.slot(ssa, op)
    }

    /// 由分配 op `op` 在 `at` 处建出槽的初值
    pub(crate) fn default_value(&self, ssa: &mut SsaCfg<'_>, op: OpId, at: At, elem: &Type<'static>) -> Option<ValueId> {
        let name = String::from(&**ssa.op(op).data().name());
        self.allocs.get(&name)?.default_value(ssa, op, at, elem)
    }

    /// `op` 对槽 `slot` 的访问；没登记或不可提升为 `None`
    pub(crate) fn access(&self, ssa: &SsaCfg<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        self.accesses.handler(ssa, op)?.access(ssa, op, slot)
    }

    /// 读 op `op` 读到的值（槽里当前是 `reaching`），见 [`SlotAccess::loaded`]
    pub(crate) fn loaded(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> ValueId {
        let name = String::from(&**ssa.op(op).data().name());
        self.accesses.get(&name).map_or(reaching, |h| h.loaded(ssa, op, reaching))
    }

    /// 写 op `op` 写完后槽里的值，见 [`SlotAccess::stored`]
    pub(crate) fn stored(&self, ssa: &mut SsaCfg<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let name = String::from(&**ssa.op(op).data().name());
        self.accesses.get(&name)?.stored(ssa, op, reaching)
    }
}
