//! async 方言自己的结构约束（`Async.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。报错同上游。

use crate::traits::type_constraint;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, OpId, StaticSingleAssignment, Ty, TypeData, ValueId};

use super::await_::unwrapped;
use crate::shaped::dialect_type;
use super::FuncOp;
use crate::{Constraint, ContextConstraint, Printer};

/// 名为 `name` 的方言类型（`!async.token` 等）
fn is_ext(itn: &Interners, t: Ty, name: &str) -> bool {
    dialect_type(itn, t) == Some(name)
}

fn is_token(itn: &Interners, t: Ty) -> bool {
    is_ext(itn, t, "async.token")
}

fn is_value(itn: &Interners, t: Ty) -> bool {
    is_ext(itn, t, "async.value")
}

/// 函数类型的结果；不是函数类型为空
fn function_results(itn: &Interners, t: Ty) -> &[Ty] {
    match itn.ty_data(t) {
        TypeData::Function { results, .. } => results,
        _ => &[],
    }
}

/// `async.await`：操作数是 `!async.token` 或 `!async.value`（ODS 类型约束），等 token 时没有结果，
/// 等 value 时结果是解开的类型（`AwaitOp::verify`）
pub struct Await;

impl Constraint<(Ty, Option<Ty>)> for Await {
    fn check(itn: &Interners, (operand, result): (Ty, Option<Ty>)) -> Result<(), String> {
        let arg = operand;
        if !is_token(itn, arg) && !is_value(itn, arg) {
            return Err(format!("operand #0 must be async value type or async token type, but got '{arg}'", arg = Printer::type_text(itn, arg)));
        }
        if is_token(itn, arg) && result.is_some() {
            return Err(String::from("awaiting on a token must have empty result"));
        }
        if let (Some(want), Some(got)) = (unwrapped(itn, arg), result) {
            if got != want {
                return Err(format!("result type '{got}' does not match async value type '{want}'", got = Printer::type_text(itn, got), want = Printer::type_text(itn, want)));
            }
        }
        Ok(())
    }
}

/// `async.func`：至少一个结果，结果都是 `!async.value` / `!async.token`，token 只能在第一个（`FuncOp::verify`）
pub struct AsyncFunc;

impl Constraint<(Ty,)> for AsyncFunc {
    fn check(itn: &Interners, (ty,): (Ty,)) -> Result<(), String> {
        let results = function_results(itn, ty);
        if results.is_empty() {
            return Err(String::from("result is expected to be at least of size 1, but got 0"));
        }
        for (i, &t) in results.iter().enumerate() {
            if !is_token(itn, t) && !is_value(itn, t) {
                return Err(format!("result type must be async value type or async token type, but got '{}'", Printer::type_text(itn, t)));
            }
            if is_token(itn, t) && i != 0 {
                return Err(format!(" results' (optional) async token type is expected to appear as the 1st return value, but got {}", i + 1));
            }
        }
        Ok(())
    }
}

/// `async.return`：操作数类型等于外层 `async.func` 结果（去掉开头的 token）解开后的类型（`ReturnOp::verify`）
pub struct AsyncReturn;

impl ContextConstraint<(&Vec<ValueId>,)> for AsyncReturn {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(func) = ssa.op(op).ancestors().find_map(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        let mut results = function_results(itn, func.function_type);
        if results.first().is_some_and(|&t| is_token(itn, t)) {
            results = &results[1..];
        }
        let want: Vec<Option<Ty>> = results.iter().map(|&t| unwrapped(itn, t)).collect();
        let got = operands.iter().map(|v| ssa.value(*v).ty());
        if want.len() != operands.len() || !got.zip(&want).all(|(g, w)| *w == Some(g)) {
            return Err(String::from("operand types do not match the types returned from the parent FuncOp"));
        }
        Ok(())
    }
}

// 方言自己的类型约束（`AsyncTypes.td`），在 `traits(..)` 里写 `AnyTypeOf<名字>(字段)`，名字同 ODS。

type_constraint!(
    #[doc = "`Async_TokenType`：`!async.token`"]
    Async_TokenType,
    "async token type",
    |itn, ty| is_ext(itn, ty, "async.token")
);
type_constraint!(
    #[doc = "`Async_ValueType`：`!async.value`"]
    Async_ValueType,
    "async value type",
    |itn, ty| is_ext(itn, ty, "async.value")
);
type_constraint!(
    #[doc = "`Async_GroupType`：`!async.group`"]
    Async_GroupType,
    "async group type",
    |itn, ty| is_ext(itn, ty, "async.group")
);
type_constraint!(
    #[doc = "`Async_CoroIdType`：`!async.coro.id`"]
    Async_CoroIdType,
    "switched-resume coroutine identifier",
    |itn, ty| is_ext(itn, ty, "async.coro.id")
);
type_constraint!(
    #[doc = "`Async_CoroHandleType`：`!async.coro.handle`"]
    Async_CoroHandleType,
    "coroutine handle",
    |itn, ty| is_ext(itn, ty, "async.coro.handle")
);
type_constraint!(
    #[doc = "`Async_CoroStateType`：`!async.coro.state`"]
    Async_CoroStateType,
    "saved coroutine state",
    |itn, ty| is_ext(itn, ty, "async.coro.state")
);

/// `Async_AnyValueOrTokenType`
#[allow(non_camel_case_types)]
pub type Async_AnyValueOrTokenType = (Async_ValueType, Async_TokenType);

/// `Async_AnyAsyncType`
#[allow(non_camel_case_types)]
pub type Async_AnyAsyncType = (Async_ValueType, Async_TokenType, Async_GroupType);

/// `runtime.load` / `runtime.store`：值的类型是 `!async.value<T>` 的 `T`
pub struct ValueOfStorage;

impl crate::TypesMatchWith for ValueOfStorage {
    const SUMMARY: &'static str = "type of 'value' matches element type of 'storage'";

    fn transform(itn: &Interners, from: Ty) -> Option<Ty> {
        unwrapped(itn, from)
    }
}
