//! gpu 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `GPUBase.td`、`GPUOps.td`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, StaticSingleAssignment, Traits, Ty, TypeData, ValueId};

use crate::{ContextConstraint, Printer};
use crate::shaped::Shaped;

/// `DynamicSharedMemory(result_memref)`：在有符号表的 op 里；地址空间 workgroup；形状不是静态的（`DynamicSharedMemoryOp::verify`）
pub struct DynamicSharedMemory;

impl ContextConstraint<(Ty,)> for DynamicSharedMemory {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (ty,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let mut at = ssa.op(op).parent_op();
        let mut in_table = false;
        while let Some(p) = at {
            if ctx.has_trait(ssa.op(p).data(), Traits::SYMBOL_TABLE) {
                in_table = true;
                break;
            }
            at = ssa.op(p).parent_op();
        }
        if !in_table {
            return Err(String::from("must be inside an op with symbol table").into());
        }
        let Some(m) = Shaped::memref(ty, itn) else { return Ok(()) };
        if !m.memory_space(itn).is_some_and(|s| Printer::attr_text(itn, s).contains("workgroup")) {
            return Err(String::from("address space must be address_space<workgroup>").into());
        }
        if m.shape.is_some_and(|d| d.iter().all(|x| !matches!(x, mlircontext::Dim::Dynamic))) {
            return Err(String::from("result memref type must be memref<?xi8, #gpu.address_space<workgroup>>").into());
        }
        Ok(())
    }
}

/// `GpuReturn(operands)`：个数、类型同所在 `gpu.func` 的结果（`gpu::ReturnOp::verify`）
pub struct GpuReturn;

impl ContextConstraint<(&Vec<ValueId>,)> for GpuReturn {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<crate::dialects::gpu::Func>()) else { return Ok(()) };
        let itn = ssa.cfg().interners();
        let TypeData::Function { results, .. } = itn.ty_data(f.function_type) else { return Ok(()) };
        if results.len() != operands.len() {
            return Err(format!("expected {} result operands", results.len()).into());
        }
        for (i, (&t, &v)) in results.iter().zip(operands).enumerate() {
            if ssa.value(v).ty() != t {
                return Err(format!("unexpected type `{}' for operand #{i}", Printer::type_text(itn, ssa.value(v).ty())).into());
            }
        }
        Ok(())
    }
}
