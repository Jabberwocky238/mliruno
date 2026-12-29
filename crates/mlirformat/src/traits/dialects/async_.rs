//! async_ 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `Async.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Interners, Ty, TypeData};

use crate::{Body, Constraint, Cursor, Printer};
use crate::traits::type_constraint;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct AsyncTy;

impl AsyncTy {
    /// `!async.value<T>` 的 `T`
    pub(crate) fn unwrapped(itn: &Interners, t: Ty) -> Option<Ty> {
        let body = Body::of_ty(itn, t, "async.value").filter(|b| !b.is_empty())?.trim();
        let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
        Some(Cursor::fixed_type(itn, inner))
    }

    /// 名为 `name` 的方言类型（`!async.token` 等）
    pub(crate) fn is_ext(itn: &Interners, t: Ty, name: &str) -> bool {
        Body::name_ty(itn, t) == Some(name)
    }

    pub(crate) fn is_token(itn: &Interners, t: Ty) -> bool {
        AsyncTy::is_ext(itn, t, "async.token")
    }

    /// 函数类型的结果；不是函数类型为空
    pub(crate) fn function_results(itn: &Interners, t: Ty) -> &[Ty] {
        match itn.ty_data(t) {
            TypeData::Function { results, .. } => results,
            _ => &[],
        }
    }
}

fn is_value(itn: &Interners, t: Ty) -> bool {
    AsyncTy::is_ext(itn, t, "async.value")
}

/// `async.await`：操作数是 `!async.token` 或 `!async.value`（ODS 类型约束），等 token 时没有结果，
/// 等 value 时结果是解开的类型（`AwaitOp::verify`）
pub struct Await;

impl Constraint<(Ty, Option<Ty>)> for Await {
    fn check(itn: &Interners, (operand, result): (Ty, Option<Ty>)) -> Result<(), String> {
        let arg = operand;
        if !AsyncTy::is_token(itn, arg) && !is_value(itn, arg) {
            return Err(format!("operand #0 must be async value type or async token type, but got '{arg}'", arg = Printer::type_text(itn, arg)));
        }
        if AsyncTy::is_token(itn, arg) && result.is_some() {
            return Err(String::from("awaiting on a token must have empty result"));
        }
        if let (Some(want), Some(got)) = (AsyncTy::unwrapped(itn, arg), result) {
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
        let results = AsyncTy::function_results(itn, ty);
        if results.is_empty() {
            return Err(String::from("result is expected to be at least of size 1, but got 0"));
        }
        for (i, &t) in results.iter().enumerate() {
            if !AsyncTy::is_token(itn, t) && !is_value(itn, t) {
                return Err(format!("result type must be async value type or async token type, but got '{}'", Printer::type_text(itn, t)));
            }
            if AsyncTy::is_token(itn, t) && i != 0 {
                return Err(format!(" results' (optional) async token type is expected to appear as the 1st return value, but got {}", i + 1));
            }
        }
        Ok(())
    }
}

type_constraint!(
    #[doc = "`Async_TokenType`：`!async.token`"]
    Async_TokenType,
    "async token type",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.token")
);

type_constraint!(
    #[doc = "`Async_ValueType`：`!async.value`"]
    Async_ValueType,
    "async value type",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.value")
);

type_constraint!(
    #[doc = "`Async_GroupType`：`!async.group`"]
    Async_GroupType,
    "async group type",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.group")
);

type_constraint!(
    #[doc = "`Async_CoroIdType`：`!async.coro.id`"]
    Async_CoroIdType,
    "switched-resume coroutine identifier",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.coro.id")
);

type_constraint!(
    #[doc = "`Async_CoroHandleType`：`!async.coro.handle`"]
    Async_CoroHandleType,
    "coroutine handle",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.coro.handle")
);

type_constraint!(
    #[doc = "`Async_CoroStateType`：`!async.coro.state`"]
    Async_CoroStateType,
    "saved coroutine state",
    |itn, ty| AsyncTy::is_ext(itn, ty, "async.coro.state")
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
        AsyncTy::unwrapped(itn, from)
    }
}
