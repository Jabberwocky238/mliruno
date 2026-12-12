use super::*;

/// Determines if all input shapes are equal
#[mlir::op(
    "shape.cstr_eq",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative)
)]
pub struct CstrEqOp {
    pub shapes: Vec<ValueId>,
    pub result: Type<'static>,
}
