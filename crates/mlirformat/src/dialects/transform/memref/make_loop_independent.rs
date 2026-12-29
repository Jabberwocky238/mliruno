use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.memref.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), I64Attr(num_loops))
)]
pub struct MemRefMakeLoopIndependentOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attr,
    pub transformed: Ty,
}
