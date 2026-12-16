//! func 方言自己的结构约束（`FuncOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, Ty, Type, ValueId};

use super::FuncOp;
use crate::{Constraint, SsaCfg, VerifyMsg};

/// `func.return`：操作数个数与类型同所在函数的结果（`ReturnOp::verify`）
pub struct ReturnMatchesFunc;

impl Constraint<(&Vec<ValueId>,)> for ReturnMatchesFunc {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        let Some(ft) = f.function_type.function() else { return Ok(()) };
        if operands.len() != ft.results.len() {
            return Err(format!("has {} operands, but enclosing function (@{}) returns {}", operands.len(), f.sym_name, ft.results.len()).into());
        }
        for (i, (v, want)) in operands.iter().zip(&ft.results).enumerate() {
            if ssa.value(*v).ty() != want {
                let got = ssa.value(*v).ty();
                // 上游这里是 emitError()：不带 op 前缀
                return Err(VerifyMsg::plain(format!("type of return operand {i} ('{got}') doesn't match function result type ('{want}') in function @{}", f.sym_name)));
            }
        }
        Ok(())
    }
}

/// `func.call_indirect`：被调函数类型的参数、结果同实参、结果（ODS 的两条 `PredOpTrait`）
pub struct CalleeTypes;

impl Constraint<(&ValueId, &Vec<ValueId>, &Vec<Ty>)> for CalleeTypes {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (callee, args, results): (&ValueId, &Vec<ValueId>, &Vec<Ty>)) -> Result<(), crate::VerifyMsg> {
        let Some(ft) = ssa.value(*callee).ty().function() else { return Ok(()) };
        if ft.inputs.len() != args.len() || ft.inputs.iter().zip(args).any(|(t, v)| ssa.value(*v).ty() != t) {
            return Err(String::from("failed to verify that callee input types match argument types").into());
        }
        if ft.results.len() != results.len() || ft.results.iter().zip(results).any(|(t, &r)| t != ssa.interners().legacy_type(r)) {
            return Err(String::from("failed to verify that callee result types match result types").into());
        }
        Ok(())
    }
}

/// `func.func`：有函数体时入口块参数同签名的参数（`FunctionOpInterface::verifyBody`）
pub struct EntryMatchesSignature;

impl Constraint<(&Type<'static>, &RegionId)> for EntryMatchesSignature {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ty, body): (&Type<'static>, &RegionId)) -> Result<(), crate::VerifyMsg> {
        let Some(ft) = ty.function() else { return Ok(()) };
        let Some(&entry) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(entry).args();
        if args.len() != ft.inputs.len() {
            return Err(format!("entry block must have {} arguments to match function signature", ft.inputs.len()).into());
        }
        for (i, (v, want)) in args.iter().zip(&ft.inputs).enumerate() {
            let got = ssa.value(*v).ty();
            if got != want {
                return Err(format!("type of entry block argument #{i}('{got}') must match the type of the corresponding argument in function signature('{want}')").into());
            }
        }
        Ok(())
    }
}
