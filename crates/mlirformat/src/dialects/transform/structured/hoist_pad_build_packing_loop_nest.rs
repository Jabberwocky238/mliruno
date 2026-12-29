use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.structured.hoist_pad.build_packing_loop_nest",
    format = "$target `above` $loop (`,` `transpose` `by` $transpose^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(loop_), TransformHandleTypeInterface(packing_loop), HoistPadTranspose(transpose), DenseI64ArrayAttr(transpose))
)]
pub struct HoistPadBuildPackingLoopNestOp {
    pub target: ValueId,
    #[name = "loop"]
    pub loop_: ValueId,
    #[attr(dense = "i64", default = "array<i64>")]
    pub transpose: Option<Attr>,
    pub packing_loop: Ty,
}
