//! llvm 方言的槽：入口块里元素个数为常量 1 的 `llvm.alloca`（LLVM 语义下每次执行到 alloca 都分配一次，所以只提升入口块的），
//! 由类型与元素类型相同、非 volatile 的 `llvm.load` / `llvm.store` 访问（原子的也行，同 MLIR）。初值为 `llvm.mlir.undef`。
//! 可删的用法（MLIR `canUsesBeRemoved`）：`lifetime.start/end`、`invariant.start/end`、`dbg.declare`；
//! 地址别名：`bitcast`、`addrspacecast`、全零常量下标的 `getelementptr`、`launder/strip.invariant.group`。
//! 不做 SROA，不处理 gep 进槽内部，读写类型不同的不提升。

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, SsaCfg};

use super::{Access, Allocation,  SlotAccess};

/// 值 `v` 是常量 1（`llvm.mlir.constant(1 : iN)`）
fn is_one(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    let Some(def) = ssa.value(v).defining_op() else { return false };
    let Some(c) = ssa.op(def).get::<llvm::ConstantOp>() else { return false };
    matches!(&c.value, Attribute::Int { lit, .. } if lit.trim() == "1")
}

impl<'a> Allocation<'a> for llvm::AllocaOp {
    fn slot(&self, ssa: &SsaCfg<'a>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        if self.inalloca || !is_one(ssa, self.array_size) {
            return None;
        }
        let home = ssa.op(op).parent_block()?;
        if ssa.region(ssa.block(home).parent()?).blocks().first() != Some(&home) {
            return None;
        }
        let Attribute::Type(elem) = &self.elem_type else { return None };
        Some((ssa.op(op).result(0), elem.clone()))
    }

    fn default_value(&self, ssa: &mut SsaCfg<'a>, at: At, elem: &Type<'static>) -> Option<ValueId> {
        // 同上游 `LLVM::AllocaOp::getDefaultValue`：没写过就读到 `llvm.mlir.undef`
        let u = llvm::UndefOp { res: elem.clone(), ..Default::default() };
        let op = ssa.create("llvm.mlir.undef", mlircontext::Op::state(&u));
        ssa.op_mut(op).insert(at);
        Some(ssa.op(op).result(0))
    }
}

/// 槽 `slot` 的元素类型（分配它的 `llvm.alloca` 的 `elem_type`）
fn elem_of(ssa: &SsaCfg<'_>, slot: ValueId) -> Option<Type<'static>> {
    let a = ssa.op(ssa.value(slot).defining_op()?).get::<llvm::AllocaOp>()?;
    match a.elem_type {
        Attribute::Type(t) => Some(t),
        _ => None}
}

impl<'a> SlotAccess<'a> for llvm::LoadOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (!self.volatile_ && self.addr == slot && elem_of(ssa, slot).as_ref() == Some(&self.res)).then(|| Access::Load(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::StoreOp {
    fn access(&self, ssa: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        let elem = elem_of(ssa, slot);
        let same = elem.as_ref().is_some_and(|e| e == ssa.value(self.value).ty());
        (!self.volatile_ && self.addr == slot && self.value != slot && same).then_some(Access::Store(self.value))
    }
}

/// 只用到地址的 op：用到槽（或它的别名）就是可删的用法
impl<'a> SlotAccess<'a> for llvm::LifetimeStartOp {
    fn access(&self, _: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::LifetimeEndOp {
    fn access(&self, _: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

/// 结果（标记）只给 `invariant.end` 用时可删
impl<'a> SlotAccess<'a> for llvm::InvariantStartOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        let token = ssa.op(op).result(0);
        let only_end = ssa.value(token).uses().iter().all(|u| ssa.op(u.op).get::<llvm::InvariantEndOp>().is_some());
        (self.ptr == slot && only_end).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::InvariantEndOp {
    fn access(&self, _: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

/// 槽提升后变量的位置信息随之丢掉（上游会换成 `dbg.value`，这里直接删）
impl<'a> SlotAccess<'a> for llvm::DbgDeclareOp {
    fn access(&self, _: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.addr == slot).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::BitcastOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.arg == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::AddrSpaceCastOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.arg == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

/// 下标全是常量 0 的 `getelementptr` 就是原地址
impl<'a> SlotAccess<'a> for llvm::GEPOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        let zero = self.dynamic_indices.is_empty() && self.raw_constant_indices.dense_values()?.iter().all(|&i| i == 0);
        (self.base == slot && zero).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::LaunderInvariantGroupOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::StripInvariantGroupOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}
