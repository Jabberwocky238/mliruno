#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.store`: stores the value into the runtime async.value
///
/// The `async.runtime.store` operation stores the value into the runtime
/// async.value storage.
#[mlir::op("async.runtime.store", format = "$value `,` $storage attr-dict `:` type($storage)")]
pub struct RuntimeStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(storage_ty)]
    pub storage: ValueId,
    #[dtype(el = storage_ty)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "async.value")]
    pub storage_ty: Type<'a>,
}
