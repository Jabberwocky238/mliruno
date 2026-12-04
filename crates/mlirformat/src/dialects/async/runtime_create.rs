#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.create`: creates an async runtime token or value
///
/// The `async.runtime.create` operation creates an async dialect token or
/// value. Tokens and values are created in the non-ready state.
#[mlir::op("async.runtime.create", format = "attr-dict `:` type($result)", results(result))]
pub struct RuntimeCreateOp<'a> {
    pub result: Type<'a>,
}
