//! llvm 方言的槽：元素个数为常量 1 的 `llvm.alloca`，由类型与元素类型相同、非 volatile、非原子的
//! `llvm.load` / `llvm.store` 访问（同 MLIR 的 LLVM 方言 mem2reg 的基本情形；不做 SROA，不处理 gep 进槽内部）。
//! 初值为 `llvm.mlir.poison`（MLIR 的 `LLVM::AllocaOp::getDefaultValue` 是 undef，这里取更弱的 poison）。

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, SsaCfg};

use super::{Access, Allocation, PromoteTable, SlotAccess};

pub(super) fn register(t: &mut PromoteTable) {
    t.add_allocation::<llvm::AllocaOp>().add_access::<llvm::LoadOp>().add_access::<llvm::StoreOp>();
}

/// 值 `v` 是常量 1（`llvm.mlir.constant(1 : iN)`）
fn is_one(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    let Some(def) = ssa.defining_op(v) else { return false };
    let Some(c) = ssa.get::<llvm::ConstantOp>(def) else { return false };
    matches!(&c.value, Attribute::Int { lit, .. } if lit.trim() == "1")
}

impl<'a> Allocation<'a> for llvm::AllocaOp {
    fn slot(&self, ssa: &SsaCfg<'a>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        if self.inalloca || !is_one(ssa, self.array_size) {
            return None;
        }
        let Attribute::Type(elem) = &self.elem_type else { return None };
        Some((ssa.result(op, 0), elem.clone()))
    }

    fn default_value(&self, ssa: &mut SsaCfg<'a>, at: At, elem: &Type<'static>) -> Option<ValueId> {
        let p = llvm::PoisonOp { res: elem.clone(), ..Default::default() };
        let op = ssa.create("llvm.mlir.poison", mlircontext::Op::state(&p));
        ssa.insert(op, at);
        Some(ssa.result(op, 0))
    }
}

/// 槽 `slot` 的元素类型（分配它的 `llvm.alloca` 的 `elem_type`）
fn elem_of(ssa: &SsaCfg<'_>, slot: ValueId) -> Option<Type<'static>> {
    let a = ssa.get::<llvm::AllocaOp>(ssa.defining_op(slot)?)?;
    match a.elem_type {
        Attribute::Type(t) => Some(t),
        _ => None,
    }
}

impl<'a> SlotAccess<'a> for llvm::LoadOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        let plain = !self.volatile_ && self.ordering.is_none();
        (plain && self.addr == slot && elem_of(ssa, slot).as_ref() == Some(&self.res)).then(|| Access::Load(ssa.result(op, 0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::StoreOp {
    fn access(&self, ssa: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        let plain = !self.volatile_ && self.ordering.is_none();
        let elem = elem_of(ssa, slot);
        let same = elem.as_ref().is_some_and(|e| e == ssa.value_type(self.value));
        (plain && self.addr == slot && self.value != slot && same).then_some(Access::Store(self.value))
    }
}
