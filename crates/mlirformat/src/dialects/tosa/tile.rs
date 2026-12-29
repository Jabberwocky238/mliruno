use super::*;

#[mlir::op(
    "tosa.tile",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), AnyTypeOf<Tosa_Shape>(multiples)),
    verify(TileMultiples(input1, multiples, output))
)]
pub struct TileOp {
    pub input1: ValueId,
    pub multiples: ValueId,
    pub output: Ty,
}
