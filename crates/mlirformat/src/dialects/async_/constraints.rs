//! async 方言自己的结构约束（`Async.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, Type, ValueId};

use super::await_::unwrapped;
use super::FuncOp;
use crate::{Constraint, SsaCfg};

/// 名为 `name` 的方言类型（`!async.token` 等）
fn is_ext(t: &Type<'_>, name: &str) -> bool {
    t.extended().is_some_and(|e| &*e.name == name)
}

fn is_token(t: &Type<'_>) -> bool {
    is_ext(t, "async.token")
}

fn is_value(t: &Type<'_>) -> bool {
    is_ext(t, "async.value")
}

/// `async.await`：操作数是 `!async.token` 或 `!async.value`（ODS 类型约束），等 token 时没有结果，
/// 等 value 时结果是解开的类型（`AwaitOp::verify`）
pub struct Await;

impl Constraint<(&ValueId, &Option<Type<'static>>)> for Await {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (operand, result): (&ValueId, &Option<Type<'static>>)) -> Result<(), String> {
        let arg = ssa.value(*operand).ty();
        if !is_token(arg) && !is_value(arg) {
            return Err(format!("operand #0 must be async value type or async token type, but got '{arg}'"));
        }
        if is_token(arg) && result.is_some() {
            return Err(String::from("awaiting on a token must have empty result"));
        }
        if let (Some(want), Some(got)) = (unwrapped(arg), result) {
            if *got != want {
                return Err(format!("result type '{got}' does not match async value type '{want}'"));
            }
        }
        Ok(())
    }
}

/// `async.func`：至少一个结果，结果都是 `!async.value` / `!async.token`，token 只能在第一个（`FuncOp::verify`）
pub struct AsyncFunc;

impl Constraint<(&Type<'static>,)> for AsyncFunc {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty,): (&Type<'static>,)) -> Result<(), String> {
        let results = ty.function().map_or(&[][..], |f| &f.results[..]);
        if results.is_empty() {
            return Err(String::from("result is expected to be at least of size 1, but got 0"));
        }
        for (i, t) in results.iter().enumerate() {
            if !is_token(t) && !is_value(t) {
                return Err(format!("result type must be async value type or async token type, but got '{t}'"));
            }
            if is_token(t) && i != 0 {
                return Err(format!(" results' (optional) async token type is expected to appear as the 1st return value, but got {}", i + 1));
            }
        }
        Ok(())
    }
}

/// `async.return`：操作数类型等于外层 `async.func` 结果（去掉开头的 token）解开后的类型（`ReturnOp::verify`）
pub struct AsyncReturn;

impl Constraint<(&Vec<ValueId>,)> for AsyncReturn {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), String> {
        let Some(func) = ssa.op(op).ancestors().find_map(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        let mut results = func.function_type.function().map_or(&[][..], |f| &f.results[..]);
        if results.first().is_some_and(is_token) {
            results = &results[1..];
        }
        let want: Vec<Option<Type<'static>>> = results.iter().map(unwrapped).collect();
        let got = operands.iter().map(|v| ssa.value(*v).ty());
        if want.len() != operands.len() || !got.zip(&want).all(|(g, w)| w.as_ref() == Some(g)) {
            return Err(String::from("operand types do not match the types returned from the parent FuncOp"));
        }
        Ok(())
    }
}
