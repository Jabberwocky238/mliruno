#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.func`: async function operation
///
/// An async function is like a normal function, but supports non-blocking
/// await. Internally, async function is lowered to the LLVM coroutinue with
/// async runtime intrinsic. It can return an async token and/or async values.
/// The token represents the execution state of async function and can be used
/// when users want to express dependencies on some side effects, e.g.,
/// the token becomes available once every thing in the func body is executed.
///
/// Example:
///
/// ```mlir
/// // Async function can't return void, it always must be some async thing.
/// async.func @async.0() -> !async.token {
///   return
/// }
///
/// // Function returns only async value.
/// async.func @async.1() -> !async.value<i32> {
///   %0 = arith.constant 42 : i32
///   return %0 : i32
/// }
///
/// // Implicit token can be added to return types.
/// async.func @async.2() -> !async.token, !async.value<i32> {
///   %0 = arith.constant 42 : i32
///   return %0 : i32
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("async.func", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "function_type" = C::Type(Some(TypeOf::Function)), "sym_visibility" = C::Str))]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}
