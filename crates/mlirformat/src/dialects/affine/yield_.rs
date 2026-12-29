use super::*;

/// `affine.yield [%v, .. : t, ..]`：affine.for / if / parallel 的终结符
#[mlir::op(
    "affine.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(operands)),
    verify(YieldParent(operands))
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
