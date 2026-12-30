use mlircontext::ValueId;
use mlirformat::mlir;

/// 写槽
#[mlir::op(
    "test.store",
    format = "$value `,` $slot attr-dict `:` type($value)",
    traits(SameTypeOperands)
)]
pub struct Store {
    pub value: ValueId,
    pub slot: ValueId,
}
