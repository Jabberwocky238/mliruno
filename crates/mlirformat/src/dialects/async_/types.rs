//! async 方言的类型；参数、写法同上游 ODS。

use mlircontext::Ty;

use crate::mlir;

/// 协程句柄
#[mlir::ty("async.coro.handle")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroHandleType;

/// 协程标识
#[mlir::ty("async.coro.id")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroIdType;

/// 协程挂起时存下的状态
#[mlir::ty("async.coro.state")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoroStateType;

/// 一组异步值
#[mlir::ty("async.group")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroupType;

/// 异步操作完成的令牌
#[mlir::ty("async.token")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenType;

/// 异步算出的值
#[mlir::ty(
    "async.value",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueType {
    pub value: Ty,
}
