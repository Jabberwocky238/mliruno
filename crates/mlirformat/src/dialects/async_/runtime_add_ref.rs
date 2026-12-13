use super::*;

/// adds a reference to async value
#[mlir::op(
    "async.runtime.add_ref",
    format = "$operand attr-dict `:` type($operand)"
)]
pub struct RuntimeAddRefOp {
    pub operand: ValueId,
    #[attr(int = "i64")]
    pub count: Attribute<'static>,
}
