use super::*;

/// Determines if all input shapes are equal
#[mlir::op(
    "shape.cstr_eq",
    format = "$shapes attr-dict `:` type($shapes)",
    traits(IsCommutative, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shapes), AnyTypeOf<Shape_WitnessType>(result))
)]
pub struct CstrEqOp {
    pub shapes: Vec<ValueId>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'static>,
}
