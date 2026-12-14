use super::*;

/// stores the value into the runtime async.value
#[mlir::op(
    "async.runtime.store",
    format = "$value `,` $storage attr-dict `:` type($storage)",
    traits(AnyType(value), AnyTypeOf<Async_ValueType>(storage), TypesMatchWith<ValueOfStorage>(storage, value))
)]
pub struct RuntimeStoreOp {
    pub value: ValueId,
    #[dtype(stripped = "!async.value")]
    pub storage: ValueId,
}
