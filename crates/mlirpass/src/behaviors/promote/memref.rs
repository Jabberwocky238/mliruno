//! memref 方言的槽：只有一个元素、形状静态的 `memref.alloca`（元素类型不限，同上游），由 `memref.load` / `memref.store` 访问。
//! 初值为 `ub.poison`（同 MLIR 的 `memref::AllocaOp::getDefaultValue`）。

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{memref, ub};
use mlircontext::{At, StaticSingleAssignment};

use super::{Access, Allocation,  SlotAccess};

impl<'a> Allocation<'a> for memref::AllocaOp {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        let ctx = ssa.ctx();
        let Some(s) = Shaped::memref(self.memref, ctx) else { return None };
        if !self.dynamic_sizes.is_empty() || ctx.element_count(self.memref) != Some(1) {
            return None;
        }
        let elem = s.elem().clone();
        Some((ssa.op(op).results()[0], elem))
    }

    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, at: At, elem: Ty) -> Option<ValueId> {
        let ctx = &ssa.ctx().clone();
        let p = ub::PoisonOp { result: elem, ..Default::default() };
        let op = ssa.create("ub.poison", mlircontext::Op::to_op(&p, ctx));
        ssa.op_mut(op).insert(at);
        Some(ssa.op(op).results()[0])
    }
}

impl<'a> SlotAccess<'a> for memref::LoadOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot).then(|| Access::Load(ssa.op(op).results()[0]))
    }
}

impl<'a> SlotAccess<'a> for memref::StoreOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot && self.value != slot).then_some(Access::Store(self.value))
    }
}
