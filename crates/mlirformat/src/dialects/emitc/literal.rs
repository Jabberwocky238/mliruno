use super::*;

/// Literal operation
#[mlir::op(
    "emitc.literal",
    format = "$value attr-dict `:` type($result)",
    traits(Pure)
)]
pub struct LiteralOp {
    pub value: String,
    pub result: Ty,
}
