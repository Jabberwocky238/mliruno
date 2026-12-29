//! async_ 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `Async.cpp`。报错同上游。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, StaticSingleAssignment, Ty, ValueId};

use crate::ContextConstraint;
use crate::dialects::async_::FuncOp;
use crate::traits::AsyncTy;

/// `async.return`：操作数类型等于外层 `async.func` 结果（去掉开头的 token）解开后的类型（`ReturnOp::verify`）
pub struct AsyncReturn;

impl ContextConstraint<(&Vec<ValueId>,)> for AsyncReturn {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(func) = ssa.op(op).ancestors().find_map(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        let mut results = AsyncTy::function_results(itn, func.function_type);
        if results.first().is_some_and(|&t| AsyncTy::is_token(itn, t)) {
            results = &results[1..];
        }
        let want: Vec<Option<Ty>> = results.iter().map(|&t| AsyncTy::unwrapped(itn, t)).collect();
        let got = operands.iter().map(|v| ssa.value(*v).ty());
        if want.len() != operands.len() || !got.zip(&want).all(|(g, w)| *w == Some(g)) {
            return Err(String::from("operand types do not match the types returned from the parent FuncOp"));
        }
        Ok(())
    }
}
