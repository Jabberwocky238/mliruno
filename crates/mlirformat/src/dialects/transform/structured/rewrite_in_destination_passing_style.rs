use super::*;

#[mlir::op(
    "transform.structured.rewrite_in_destination_passing_style",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct RewriteInDestinationPassingStyleOp {
    pub target: ValueId,
    pub transformed: Ty,
}
