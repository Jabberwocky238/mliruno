use super::*;

#[mlir::op(
    "llvm.intr.expect",
    format = "$val `,` $expected attr-dict `:` type($val)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct ExpectOp {
    pub val: ValueId,
    pub expected: ValueId,
    pub res: Ty,
}
