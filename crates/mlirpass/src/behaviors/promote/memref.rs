//! memref 方言的槽：只有一个元素、形状静态的 `memref.alloca`（元素类型不限，同上游），由 `memref.load` / `memref.store` 访问。
//! 初值为 `ub.poison`（同 MLIR 的 `memref::AllocaOp::getDefaultValue`）。

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{memref, ub};
use mlircontext::{At, StaticSingleAssignment};

use super::{Access, Allocation,  SlotAccess};

impl<'a> Allocation<'a> for memref::AllocaOp {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        let Ok(s) = Shaped::memref(ssa.cfg().interners().legacy_type(self.memref)) else { return None };
        if !self.dynamic_sizes.is_empty() || ssa.cfg().interners().legacy_type(self.memref).element_count() != Some(1) {
            return None;
        }
        let elem = s.elem().clone();
        Some((ssa.op(op).result(0), elem))
    }

    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, at: At, elem: Ty) -> Option<ValueId> {
        let p = ub::PoisonOp { result: ssa.cfg().interners().legacy_ty(&elem), ..Default::default() };
        let op = ssa.create("ub.poison", mlircontext::Op::state(&p, ssa.cfg().interners()));
        ssa.op_mut(op).insert(at);
        Some(ssa.op(op).result(0))
    }
}

impl<'a> SlotAccess<'a> for memref::LoadOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot).then(|| Access::Load(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for memref::StoreOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.memref == slot && self.value != slot).then_some(Access::Store(self.value))
    }
}
