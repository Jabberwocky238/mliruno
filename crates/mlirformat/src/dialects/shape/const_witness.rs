use super::*;

use mlircontext::Attr;

/// An operation that returns a statically known witness value
#[mlir::op(
    "shape.const_witness",
    format = "$passing attr-dict",
    traits(Pure, ConstantLike, BoolAttr(passing), AnyTypeOf<Shape_WitnessType>(result))
)]
pub struct ConstWitnessOp {
    pub passing: Attr,
    #[dtype(is = "!shape.witness")]
    pub result: Ty,
}
