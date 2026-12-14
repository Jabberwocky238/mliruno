use super::*;

#[mlir::op(
    "transform.structured.hoist_pad",
    format = "$target `by` $num_loops `loops` (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), HoistPadTranspose(transpose), I64Attr(num_loops), DenseI64ArrayAttr(transpose))
)]
pub struct HoistPadOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'static>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub transpose: Option<Attribute<'static>>,
    pub transformed: Type<'static>,
}
