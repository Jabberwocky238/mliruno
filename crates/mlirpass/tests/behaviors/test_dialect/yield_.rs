use mlircontext::ValueId;
use mlirformat::mlir;

/// test.if 的终结符
#[mlir::op(
    "test.yield",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator, NoMemoryEffect)
)]
pub struct Yield {
    pub value: ValueId,
}
