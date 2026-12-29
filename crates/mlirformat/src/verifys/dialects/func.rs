//! func 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `FuncOps.cpp`。报错同上游。

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, StaticSingleAssignment, Ty, TypeData, ValueId};

use crate::{ContextConstraint, Printer, VerifyMsg};
use crate::dialects::func::FuncOp;

/// `func.return`：操作数个数与类型同所在函数的结果（`ReturnOp::verify`）
pub struct FuncReturnMatchesFunc;

impl ContextConstraint<(&Vec<ValueId>,)> for FuncReturnMatchesFunc {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        let itn = ssa.cfg().interners();
        let TypeData::Function { results, .. } = itn.ty_data(f.function_type) else { return Ok(()) };
        if operands.len() != results.len() {
            return Err(format!("has {} operands, but enclosing function (@{}) returns {}", operands.len(), f.sym_name, results.len()).into());
        }
        for (i, (v, &want)) in operands.iter().zip(results).enumerate() {
            let got = ssa.value(*v).ty();
            if got != want {
                // 上游这里是 emitError()：不带 op 前缀
                return Err(VerifyMsg::plain(format!("type of return operand {i} ('{got}') doesn't match function result type ('{want}') in function @{}", f.sym_name, got = Printer::type_text(itn, got), want = Printer::type_text(itn, want))));
            }
        }
        Ok(())
    }
}

/// `func.func`：有函数体时入口块参数同签名的参数（`FunctionOpInterface::verifyBody`）
pub struct EntryMatchesSignature;

impl ContextConstraint<(Ty, &RegionId)> for EntryMatchesSignature {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (ty, body): (Ty, &RegionId)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let TypeData::Function { inputs, .. } = itn.ty_data(ty) else { return Ok(()) };
        let Some(&entry) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(entry).args();
        if args.len() != inputs.len() {
            return Err(format!("entry block must have {} arguments to match function signature", inputs.len()).into());
        }
        for (i, (v, &want)) in args.iter().zip(inputs).enumerate() {
            let got = ssa.value(*v).ty();
            if got != want {
                return Err(format!("type of entry block argument #{i}('{}') must match the type of the corresponding argument in function signature('{}')", Printer::type_text(itn, got), Printer::type_text(itn, want)).into());
            }
        }
        Ok(())
    }
}
