#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.load`: loads the value from the runtime async.value
///
/// The `async.runtime.load` operation loads the value from the runtime
/// async.value storage.
#[mlir::op("async.runtime.load", format = "$storage attr-dict `:` type($storage)", results(result))]
pub struct RuntimeLoadOp<'a> {
    #[slot(storage_ty)]
    pub storage: ValueId,
    #[dtype(strip = "async.value")]
    pub storage_ty: Type<'a>,
    #[dtype(el = storage_ty)]
    pub result: Type<'a>,
}
