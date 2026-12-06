//! memref 方言的槽：只有一个元素、形状静态的 `memref.alloca`（元素为整数 / index / 浮点），由 `memref.load` / `memref.store` 访问。
//! 初值为 `ub.poison`（同 MLIR 的 `memref::AllocaOp::getDefaultValue`）。

use mlircontext::{OpId, Type, ValueId};
use mlirformat::dialects::{memref, ub};
use mlirformat::{At, SsaCfg};

use super::{Access, Allocation, PromoteTable, SlotAccess};

pub(super) fn register(t: &mut PromoteTable) {
    t.add_allocation::<memref::AllocaOp>().add_access::<memref::LoadOp>().add_access::<memref::StoreOp>();
}

/// 能放进槽、建得出初值的元素类型
fn supported(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_))
}

impl<'a> Allocation<'a> for memref::AllocaOp {
    fn slot(&self, ssa: &SsaCfg<'a>, op: OpId) -> Option<(ValueId, Type<'static>)> {
        let Type::Shaped(s) = &self.memref else { return None };
        if s.kind != mlircontext::ShapedKind::MemRef || !self.dynamic_sizes.is_empty() || self.memref.element_count() != Some(1) {
            return None;
        }
        let elem = (*s.elem).clone();
        supported(&elem).then(|| (ssa.result(op, 0), elem))
    }

    fn default_value(&self, ssa: &mut SsaCfg<'a>, at: At, elem: &Type<'static>) -> Option<ValueId> {
        let p = ub::PoisonOp { result: elem.clone(), ..Default::default() };
        let op = ssa.create("ub.poison", mlircontext::Op::state(&p));
        ssa.insert(op, at);
        Some(ssa.result(op, 0))
    }
}

impl<'a> SlotAccess<'a> for memref::LoadOp {
    fn access(&self, ssa: &SsaCfg<'a>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot).then(|| Access::Load(ssa.result(op, 0)))
    }
}

impl<'a> SlotAccess<'a> for memref::StoreOp {
    fn access(&self, _: &SsaCfg<'a>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot && self.value != slot).then_some(Access::Store(self.value))
    }
}
